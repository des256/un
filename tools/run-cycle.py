#!/usr/bin/env python3
"""Run one development cycle sequentially.

Usage: UN_WORKER='<command>' tools/run-cycle.py <cycle-dir>
       tools/run-cycle.py <cycle-dir> --integration-only

Requires a clean git worktree (commit the cycle's plan.json and prompts
first). For each task in <cycle-dir>/plan.json, in dependency order:

  - feeds <cycle-dir>/prompts/<id>.md to the worker command on stdin and
    captures its stdout; the worker is expected to work in this checkout and
    to end its output with the DONE/BLOCKED JSON object from the task prompt
  - parses that final JSON
  - verifies independently that only the task's "write" files (plus
    Cargo.lock) changed, and reruns the acceptance commands; for "test" tasks
    a `cargo test` acceptance command is run with --no-run appended, because
    those tests are expected to fail until the matching impl task lands
  - on success commits the task's changes; on failure resets the worktree and
    retries with the same prompt (UN_RETRIES attempts in total, default 2);
    a BLOCKED report is not retried and its dependents are skipped
  - writes a record to <cycle-dir>/records/<id>.<attempt>.json

After the last task it writes the integration test results (`cargo test
--workspace` in the debug and in the release profile, because code and tests
can differ under `debug_assertions`) to <cycle-dir>/integration.txt and commits
records and results. The exit status is the number of tasks that did not
finish DONE.

With --integration-only it runs no tasks and commits nothing: it only rewrites
<cycle-dir>/integration.txt from the current checkout and exits with the number
of failed profiles.

Example workers:
  UN_WORKER='claude -p'
  UN_WORKER='codex exec'
"""

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TAIL = 4000  # characters of command output kept in a record


def sh(cmd, **kw):
    return subprocess.run(
        cmd, cwd=ROOT, shell=isinstance(cmd, str), text=True,
        capture_output=True, **kw
    )


def changed_files(cycle_rel):
    out = sh(["git", "status", "--porcelain", "-uall"]).stdout
    files = []
    for line in out.splitlines():
        path = line[3:].split(" -> ")[-1].strip().strip('"')
        if not path.startswith(cycle_rel + "/") and path != cycle_rel:
            files.append(path)
    return sorted(files)


def final_json(text):
    text = text.rstrip()
    if text.endswith("```"):
        text = text[:-3].rstrip()
    for i in range(len(text) - 1, -1, -1):
        if text[i] == "{":
            try:
                parsed = json.loads(text[i:])
                if isinstance(parsed, dict) and "status" in parsed:
                    return parsed
            except json.JSONDecodeError:
                continue
    return None


def topo_order(tasks):
    order, done = [], set()
    remaining = {t["id"]: t for t in tasks}
    while remaining:
        ready = [t for t in remaining.values() if set(t["depends_on"]) <= done]
        if not ready:
            sys.exit(f"dependency cycle among: {', '.join(sorted(remaining))}")
        for t in ready:  # stable: plan order within each wave
            order.append(t)
            done.add(t["id"])
            del remaining[t["id"]]
    return order


def run_acceptance(task):
    results, ok = [], True
    for cmd in task["acceptance"]:
        run_cmd = cmd
        if task["kind"] == "test" and cmd.strip().startswith("cargo test"):
            run_cmd = cmd + " --no-run"
        try:
            r = sh(run_cmd, timeout=600)
            results.append({"cmd": run_cmd, "exit": r.returncode,
                            "output": (r.stdout + r.stderr)[-TAIL:]})
            ok &= r.returncode == 0
        except subprocess.TimeoutExpired:
            results.append({"cmd": run_cmd, "exit": None, "output": "timeout"})
            ok = False
    return ok, results


def attempt(task, prompt, worker, cycle_rel):
    r = subprocess.run(worker, cwd=ROOT, shell=True, text=True,
                       input=prompt, capture_output=True)
    report = final_json(r.stdout) or final_json(r.stderr)
    record = {
        "worker_exit": r.returncode,
        "report": report,
        "stdout_tail": r.stdout[-TAIL:],
        "stderr_tail": r.stderr[-TAIL:],
    }
    if report is None:
        return "no-report", record
    if report.get("status") == "BLOCKED":
        return "blocked", record
    record["changed_files"] = changed_files(cycle_rel)
    allowed = set(task["write"]) | {"Cargo.lock"}
    strays = [f for f in record["changed_files"] if f not in allowed]
    record["strays"] = strays
    acc_ok, record["acceptance"] = run_acceptance(task)
    if strays:
        return "wrote-outside-task", record
    if not acc_ok:
        return "acceptance-failed", record
    return "done", record


INTEGRATION = [
    ("debug", "cargo test --workspace --no-fail-fast"),
    ("release", "cargo test --workspace --release --no-fail-fast"),
]


def run_integration(cycle):
    """Runs the integration tests in every profile; returns {profile: exit}."""
    exits, parts = {}, []
    for profile, cmd in INTEGRATION:
        try:
            r = sh(cmd, timeout=600)
            exits[profile], output = r.returncode, r.stdout + r.stderr
        except subprocess.TimeoutExpired:
            exits[profile], output = None, "timeout\n"
        parts.append(f"== {profile}: {cmd}\nexit: {exits[profile]}\n{output}")
    (cycle / "integration.txt").write_text("\n".join(parts))
    return exits


def main():
    if len(sys.argv) == 3 and sys.argv[2] == "--integration-only":
        exits = run_integration(Path(sys.argv[1]).resolve())
        for profile, code in exits.items():
            print(f"integration tests ({profile}): exit {code}")
        sys.exit(sum(code != 0 for code in exits.values()))
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    worker = os.environ.get("UN_WORKER")
    if not worker:
        sys.exit("set UN_WORKER to the worker command (it gets the prompt on stdin)")
    retries = int(os.environ.get("UN_RETRIES", "2"))
    cycle = Path(sys.argv[1]).resolve()
    cycle_rel = str(cycle.relative_to(ROOT))
    if sh(["git", "status", "--porcelain"]).stdout.strip():
        sys.exit("worktree not clean; commit or stash first")
    plan = json.loads((cycle / "plan.json").read_text())
    records_dir = cycle / "records"
    records_dir.mkdir(exist_ok=True)

    status = {}  # id -> "done" | "blocked" | "failed" | "skipped"
    for task in topo_order(plan["tasks"]):
        tid = task["id"]
        bad_deps = [d for d in task["depends_on"] if status.get(d) != "done"]
        if bad_deps:
            status[tid] = "skipped"
            print(f"{tid}: skipped (needs {', '.join(bad_deps)})")
            continue
        prompt_file = cycle / "prompts" / f"{tid}.md"
        if not prompt_file.exists():
            sys.exit(f"{prompt_file} missing; run tools/render-tasks.py first")
        prompt = prompt_file.read_text()
        for n in range(1, retries + 1):
            print(f"{tid}: attempt {n} ({task['kind']}) ...", flush=True)
            verdict, record = attempt(task, prompt, worker, cycle_rel)
            record = {"task": tid, "kind": task["kind"], "attempt": n,
                      "verdict": verdict, **record}
            if verdict == "done":
                sh(["git", "add", "-A"])
                sh(["git", "commit", "-q", "--allow-empty", "-m",
                    f"{cycle.name} {tid}.{n}: done"])
            else:
                sh(["git", "reset", "-q", "--hard"])
                sh(["git", "clean", "-fdq", "-e", cycle_rel])
            (records_dir / f"{tid}.{n}.json").write_text(
                json.dumps(record, indent=2) + "\n")
            print(f"{tid}: {verdict}")
            if verdict in ("done", "blocked"):
                break
        status[tid] = verdict if verdict in ("done", "blocked") else "failed"

    exits = run_integration(cycle)
    sh(["git", "add", cycle_rel])
    sh(["git", "commit", "-q", "-m", f"{cycle.name}: records and integration"])

    print()
    for profile, code in exits.items():
        print(f"integration tests ({profile}): exit {code}")
    for tid, st in status.items():
        print(f"  {tid}: {st}")
    sys.exit(sum(st != "done" for st in status.values()))


if __name__ == "__main__":
    main()
