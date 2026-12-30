#!/usr/bin/env python3
"""Render self-contained worker prompts for one cycle.

Usage: tools/render-tasks.py <cycle-dir>

Reads <cycle-dir>/plan.json (the output of the gentasks prompt) and writes one
prompt per task to <cycle-dir>/prompts/<task-id>.md: the template for the
task's kind (prompts/test.md for "test", prompts/task.md otherwise) with
{principles} replaced by genus/principles.md and {task} by the task's JSON
object. Each rendered prompt is everything a worker may know; it can be fed to
any agent that has a checkout of this repository.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def validate(plan):
    tasks = plan.get("tasks", [])
    errors = []
    ids = [t["id"] for t in tasks]
    if len(ids) != len(set(ids)):
        errors.append("duplicate task ids")
    known = set(ids)
    for t in tasks:
        for field in ("id", "kind", "statements", "depends_on", "context", "write", "acceptance"):
            if field not in t:
                errors.append(f'{t.get("id", "?")}: missing field "{field}"')
        for dep in t.get("depends_on", []):
            if dep not in known:
                errors.append(f'{t["id"]}: unknown dependency "{dep}"')
    # Dependency cycles make the plan unrunnable.
    done = set()
    remaining = {t["id"]: set(t.get("depends_on", [])) for t in tasks}
    while remaining:
        ready = [i for i, deps in remaining.items() if deps <= done]
        if not ready:
            errors.append(f"dependency cycle among: {', '.join(sorted(remaining))}")
            break
        done.update(ready)
        for i in ready:
            del remaining[i]
    # Tasks without a dependency path between them must not write the same file.
    reach = {t["id"]: set(t.get("depends_on", [])) for t in tasks}
    changed = True
    while changed:
        changed = False
        for i, deps in reach.items():
            extra = set().union(*(reach.get(d, set()) for d in deps)) - deps
            if extra:
                deps |= extra
                changed = True
    for a in tasks:
        for b in tasks:
            if a["id"] >= b["id"]:
                continue
            if a["id"] in reach.get(b["id"], set()) or b["id"] in reach.get(a["id"], set()):
                continue
            shared = set(a.get("write", [])) & set(b.get("write", []))
            if shared:
                errors.append(f'{a["id"]} and {b["id"]} are independent but both write: {", ".join(sorted(shared))}')
    return errors


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    cycle = Path(sys.argv[1])
    plan = json.loads((cycle / "plan.json").read_text())
    errors = validate(plan)
    if errors:
        for e in errors:
            print(f"plan.json: {e}", file=sys.stderr)
        sys.exit(1)
    principles = (ROOT / "genus" / "principles.md").read_text().strip()
    templates = {
        "test": (ROOT / "prompts" / "test.md").read_text(),
        "task": (ROOT / "prompts" / "task.md").read_text(),
    }
    outdir = cycle / "prompts"
    outdir.mkdir(parents=True, exist_ok=True)
    for task in plan["tasks"]:
        template = templates["test" if task["kind"] == "test" else "task"]
        rendered = template.replace("{principles}", principles).replace(
            "{task}", json.dumps(task, indent=2)
        )
        out = outdir / f'{task["id"]}.md'
        out.write_text(rendered)
        print(f'{task["id"]} ({task["kind"]}) -> {out}')
    for entry in plan.get("unassigned", []):
        print(f"unassigned: {json.dumps(entry)}", file=sys.stderr)


if __name__ == "__main__":
    main()
