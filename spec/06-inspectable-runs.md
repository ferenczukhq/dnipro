# DNP-6 Inspectable runs

**Statement.** Every run shows what has executed, what is waiting, and why.

## Rules

1. **DNP-6.1** For any run, Dnipro MUST report: each step's status, the time it entered that status, and its last input or output.
2. **DNP-6.2** For a waiting step, Dnipro MUST report what it is waiting for, since when, and when it times out.
3. **DNP-6.3** Runs MUST be searchable by status, definition, version and age, so that runs blocked longer than expected can be found.
4. **DNP-6.4** Any manual intervention on a run (cancel, resume, skip a wait) MUST require authorization and MUST be recorded with its actor and reason.

## Example

**Run #2307 · blocked**

| | |
|---|---|
| Step | 5 · `wait_for` `payout.settled` |
| Waiting since | Mar 16 09:01 (2 days) |
| Timeout | Mar 21 09:01 |
| Last input | ACH batch 4471 sent |
