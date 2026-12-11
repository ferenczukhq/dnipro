# DNP-7 Event triggers

**Statement.** The operator says, in plain English, which event should start a flow and under which condition. Dnipro drafts the trigger, a person approves it, and from then on every matching event starts a run with its fields as the run's inputs.

## Rules

1. **DNP-7.1** Triggers MUST be drafted from natural language under the same rules as flows (DNP-1.1 to DNP-1.4): a draft is shown in structured form and cannot act until approved.
2. **DNP-7.2** A trigger MUST declare: the event it listens to, its conditions, the flow definition and version it starts, and how event fields map to run inputs.
3. **DNP-7.3** Each matching event MUST start exactly one run. An event delivered more than once MUST NOT start more than one run.
4. **DNP-7.4** Every run started by a trigger MUST record the trigger version and the event that started it.
5. **DNP-7.5** A trigger MUST be able to be paused and resumed by an authorized person, with the action recorded.

## Example

**Prompt** (author: `ana@ops`): *Start the card settlement payout whenever a card payment of 100 dollars or more is received, using the payment amount, the merchant and the merchant's bank.*

**Draft · trigger**

| | |
|---|---|
| On event | `payment.received` |
| Only when | rail is card · ≥ 100.00 USD |
| Starts | `card-settlement-payout` v3 |
| Passes | amount · merchant · bank |
| Status | awaiting approval |

Once approved, it starts runs on its own:

| Incoming event | |
|---|---|
| `payment.received` | USD 240.00 · card |
| Condition | matched |
| Run started | #2291 |
