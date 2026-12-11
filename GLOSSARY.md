# Glossary

- **Approval.** The recorded decision by an authorized person that makes a draft runnable.
- **Draft.** A proposed flow definition or trigger that cannot run.
- **Endpoint.** The source or destination of a move: ledger account, customer wallet or external rail.
- **External rail.** A payment network outside the ledger, such as ACH or a card network.
- **Flow definition.** An approved, versioned sequence of steps that moves money.
- **Idempotency key.** An identifier that makes a step safe to retry without moving money twice.
- **Run.** One execution of a flow definition.
- **Step.** One action in a flow: `move`, `pause` or `wait_for`.
- **Trigger.** An approved rule that starts runs when matching events occur.
