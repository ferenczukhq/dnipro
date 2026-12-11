# DNP-1 Flows from a prompt

**Statement.** An analyst or operator describes a flow in plain English; Dnipro drafts the steps and shows exactly what each one will do; nothing runs until a person approves it.

## Rules

1. **DNP-1.1** Dnipro MUST accept a flow description in natural language and produce a draft: an explicit list of steps, each with its endpoints, amount rule and conditions.
2. **DNP-1.2** A draft MUST NOT be executable. Only an approved flow definition can run.
3. **DNP-1.3** The draft MUST be shown to the author in the same structured form that will be stored and executed, so that what is approved is exactly what will run.
4. **DNP-1.4** Approval MUST be given by an authorized person and recorded with their identity and time. An installation MAY require approval by someone other than the author.
5. **DNP-1.5** An approved definition MUST be stored with a version. A change MUST produce a new version, which itself requires approval.
6. **DNP-1.6** Every run MUST record the definition version it follows, and MUST follow it to completion even if a newer version is approved meanwhile.
7. **DNP-1.7** The original natural-language description MUST be kept with the draft and the approved version, as part of the record.

## Rationale

The people who know how money should move are often analysts and operators. Natural-language drafting lets them define flows directly, while explicit review and approval keep a human accountable for every rule that moves money.

## Example

**Prompt** (author: `ana@ops`): *When a card payment of 100 dollars or more settles, credit the merchant's pending balance, take our platform fee, hold the rest for two days, then pay the merchant by ACH and wait for the bank to confirm.*

**Draft · `card-settlement-payout`**

| | Step | Detail |
|---|---|---|
| When | card payment settles | ≥ 100.00 USD |
| 1 | `move` acquirer → merchant pending | amount |
| 2 | `move` merchant pending → fees | fee |
| 3 | `pause` | 2 days |
| 4 | `move` merchant pending → ACH | remaining |
| 5 | `wait_for` `payout.settled` | bank confirms |
| Status | awaiting approval | |

Nothing runs until a person approves it.
