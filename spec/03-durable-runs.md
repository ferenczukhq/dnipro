# DNP-3 Durable runs

**Statement.** Each step is tracked with its status and timing. A run can wait for minutes or months and picks up exactly where it stopped.

## Rules

1. **DNP-3.1** The state of every run MUST be persisted after each step, so that a run survives process restarts, deployments and infrastructure failures.
2. **DNP-3.2** After any interruption, a run MUST resume from the first step not yet completed, and MUST NOT repeat a completed `move` (see DNP-4).
3. **DNP-3.3** Every step MUST record its status (pending, running, succeeded, waiting, retrying, failed) and its start and end times.
4. **DNP-3.4** `pause` and `wait_for` steps MUST hold state for their full duration, with no upper limit imposed by the engine other than a declared timeout.
5. **DNP-3.5** A `wait_for` step MUST declare a timeout and the action to take when it expires.

## Example

**Run #2291 · `card-settlement-payout` v3**

| Step | Duration / status |
|---|---|
| 1 · `move` acquirer → pending | 0.4 s ✓ |
| 2 · `move` pending → fees | 0.2 s ✓ |
| 3 · `pause` 2d | waiting |
| 4 · `move` pending → ACH | resumes Mar 14 09:00 |
| 5 · `wait_for` `payout.settled` | queued |
