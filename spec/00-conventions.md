# 0. Conventions

## 0.1 Keywords

The key words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT** and **MAY** in this specification are to be interpreted as described in RFC 2119 and RFC 8174 when, and only when, they appear in capitals.

## 0.2 Identifiers

Requirements are identified as `DNP-p.n`, where `p` is the primitive (1 to 7) and `n` the requirement within it. Identifiers are stable and never reused.

## 0.3 Core terms

- **Flow definition.** An approved, versioned sequence of steps that moves money.
- **Step.** One action in a flow: `move`, `pause` or `wait_for`.
- **Run.** One execution of a flow definition, with its own inputs and state.
- **Trigger.** An approved rule that starts runs when matching events occur.
- **Endpoint.** The source or destination of a move: a ledger account, a customer wallet or an external payment rail.
- **Draft.** A proposed flow definition or trigger that has not been approved and cannot run.

## 0.4 Steps

| Step | What it does |
|---|---|
| `move` | Moves an amount of one asset from one endpoint to another. |
| `pause` | Waits for a stated duration or until a stated time. |
| `wait_for` | Waits for a named event, with a timeout. |

## 0.5 Out of scope for this version

This version specifies behavior only. It does not define interfaces, a definition language, connectors for specific payment rails, or user interfaces.
