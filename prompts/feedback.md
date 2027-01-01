One development cycle has finished. Below are the plan for the cycle, the record of
every task attempt (including retries, BLOCKED reports and untestable statements), and
the results of the integration tests. Work out what this cycle taught us about the
specification in `genus/`, as opposed to what it taught us about the implementation.

<plan>{plan}</plan>
<records>{records}</records>
<integration>{integration}</integration>

Read the statements and skeleton items involved in `genus/` before judging them.

## Classify

For every failed, blocked, retried or unassigned task, every untestable statement,
every entry under `concerns` in a DONE report and every integration failure, decide the
root cause:

- `ambiguous`: the statement can be read in more than one way
- `contradictory`: statements conflict with each other or with a principle
- `missing`: the specification does not cover a case that came up
- `interface`: the skeleton makes the specified behavior impossible or awkward
- `decomposition`: the specification was fine, but the task was too large, lacked
  context, or collided with another task
- `test`: a test demanded something the specification does not say
- `implementation`: the specification and the task were fine; the worker got it wrong

Judge by the evidence, not by what the worker claimed. A task that passed only after
several retries is evidence too: check whether the retries converged on the same
misreading. Group findings that share a cause.

## Report to the specification

The first four causes concern `genus/`. For each such finding write one file
`genus/feedback/<short-name>.md` containing:

- the statement IDs and Rust items involved
- the evidence: test name, error output, the worker's own words
- the root cause
- two or three ways to change the specification or the skeleton, with their trade-offs,
  and the one you recommend

Do not edit any other file under `genus/`. A human decides what to change; the `.rs`
files are only changed while the genus is being edited, and a human reviews that.

## Report to the pipeline

Finish with one JSON object for the remaining causes and for measurement:

    {"findings": [{"cause": "...", "tasks": ["T3"], "statements": ["..."],
                   "file": "genus/feedback/....md or null", "summary": "..."}]}
