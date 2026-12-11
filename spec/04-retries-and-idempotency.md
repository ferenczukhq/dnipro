# DNP-4 Retries and idempotency

**Statement.** Temporary failures are retried with an idempotency key per step, and every attempt is kept on the record.

## Rules

1. **DNP-4.1** Every `move` step MUST carry an idempotency key derived from the run and the step, such as `run:2291:4`, and MUST send it to the ledger (VOL-1.3) and to any external rail that supports one.
2. **DNP-4.2** A retried step MUST reuse the same idempotency key, so that the money moves at most once.
3. **DNP-4.3** Retries MUST follow a declared policy: maximum attempts and backoff between attempts.
4. **DNP-4.4** Dnipro MUST distinguish temporary failures (timeouts, unavailability) from permanent ones (rejection, invalid account). Permanent failures MUST NOT be retried.
5. **DNP-4.5** Every attempt MUST be recorded with its time and outcome.
6. **DNP-4.6** When the outcome of an attempt is unknown (for example, a timeout), Dnipro MUST establish the outcome before deciding to retry, using the idempotency key or the rail's status query when available.

## Example

**Step 4 · idempotency key `run:2291:4`**

| Attempt | Outcome |
|---|---|
| 1 | timeout |
| 2 | 503 from bank |
| 3 | accepted |
| **Payments sent** | **1** |
