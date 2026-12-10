# Architecture — the rendered project

The rendered project is deliberately small: four modules with one
job each, a CLI, and a single-file smoke script. Every side effect
lives behind `SafeRuntime`; the loop itself is pure orchestration.

```mermaid
flowchart TD
    CLI[src/agent_runtime/cli.py<br/>python -m agent_runtime] --> LOOP[src/agent_runtime/loop.py<br/>run_loop — bounded rounds]
    SMOKE[scripts/smoke.py<br/>PEP 723 single-file surface] --> LOOP
    LOOP --> MODEL[src/agent_runtime/model.py<br/>ModelBackend protocol · FakeBackend]
    LOOP --> RT[src/agent_runtime/runtime.py<br/>SafeRuntime — checks + artifacts]
    RT --> SUB[subprocess<br/>argv array · shell=False · timeout · bounded output]
    LOOP --> RES[RunResult<br/>approved / exhausted + RoundRecords]
```

```mermaid
sequenceDiagram
    participant Op as Operator
    participant Loop as run_loop
    participant P as planner
    participant C as coder
    participant RT as SafeRuntime
    participant R as reviewer
    Op->>Loop: task (bounded, validated)
    loop each round, at most max_rounds
        Loop->>P: task (+ reviewer feedback)
        P-->>Loop: plan (bounded steps)
        Loop->>C: plan
        C-->>Loop: code
        opt operator approves this round's check
            Loop->>RT: run_check(name)
            RT-->>Loop: CheckResult (fail-closed on error)
        end
        Loop->>R: code
        R-->>Loop: APPROVE / REVISE: reason
    end
    Loop-->>Op: RunResult (approved / exhausted)
```

## Notes

- **Module structure:** `model.py` is the backend boundary
  (protocol + deterministic fake), `runtime.py` owns every side
  effect (subprocess checks, artifact store), `loop.py` is the
  bounded orchestration, `cli.py` is wiring only. Diagram nodes
  map to payload paths one-to-one under `template/`.
- **Ownership:** one `SafeRuntime` per run owns the check
  allowlist (copied at construction — later mutation of the
  caller's dict cannot widen it) and the artifact store. The loop
  owns the round counter; nothing else counts rounds.
- **Bounds:** task (`MAX_TASK_CHARS`), prompt
  (`MAX_PROMPT_CHARS`), response (`MAX_RESPONSE_CHARS`), plan
  steps (`MAX_PLAN_STEPS`), rounds (`max_rounds` ≤
  `MAX_ROUNDS_LIMIT`), artifacts (`MAX_ARTIFACTS` /
  `MAX_ARTIFACT_CHARS`), check output (`MAX_CHECK_OUTPUT_CHARS`)
  and check wall-clock (`CHECK_TIMEOUT_S`) are all named constants
  in the payload — Tiger Style Python, no hidden limits.
- **Failure surface:** expected failures are domain exceptions
  (`ValidationError`, `BackendError`, `CheckNotApprovedError`,
  `CheckFailedError`); the CLI maps them to exit code 2 and a
  stderr line. A failing check is fail-closed — the run ends
  rather than presenting unchecked code to the reviewer.
