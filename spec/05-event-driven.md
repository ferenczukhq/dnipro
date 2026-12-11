# DNP-5 Event-driven

**Statement.** Runs emit typed events that alerts, analytics and other systems can follow.

## Rules

1. **DNP-5.1** Every change in the state of a run or step MUST emit an event.
2. **DNP-5.2** Events MUST be typed, with a stable name and a documented set of fields. The minimum set is: `flow.started`, `step.succeeded`, `step.waiting`, `step.retrying`, `step.failed`, `flow.completed`, `flow.failed`.
3. **DNP-5.3** Each event MUST carry the run identifier, the definition version, the step (when applicable) and the time.
4. **DNP-5.4** Events for one run MUST be delivered in the order they occurred.
5. **DNP-5.5** Event delivery to consumers MUST be at least once, and every event MUST carry a unique identifier so consumers can discard duplicates.

## Example

**Event stream · run #2291**

| Time | Event |
|---|---|
| 09:00:01 | `flow.started` |
| 09:00:01 | `step.succeeded` · 1 |
| 09:00:02 | `step.succeeded` · 2 |
| 09:00:02 | `step.waiting` · 3 |
| Mar 14 09:00 | `step.retrying` · 4 |
| Mar 14 09:01 | `flow.completed` |
