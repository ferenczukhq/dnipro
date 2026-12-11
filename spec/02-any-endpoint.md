# DNP-2 Any endpoint

**Statement.** A single `move` step goes between ledger accounts, customer wallets and external payment rails. Movements outside the ledger are always recorded in Volhynia.

## Rules

1. **DNP-2.1** A `move` step MUST name a source endpoint, a destination endpoint, an asset and an amount rule.
2. **DNP-2.2** Every `move` MUST be recorded in Volhynia as a transaction (VOL-1.1), including moves that leave or enter through an external rail.
3. **DNP-2.3** A move from one external rail to another MUST pass through a ledger account, so that the ledger records both legs.
4. **DNP-2.4** A move to an external rail MUST record the rail's reference for the payment, so that it can be reconciled (see Galicia).
5. **DNP-2.5** Amounts MUST be exact integers in the asset's smallest unit (VOL-2.5).

## Matrix

| From → to | Ledger account | Customer wallet | External rail |
|---|---|---|---|
| **Ledger account** | ✓ | ✓ | ✓ |
| **Customer wallet** | ✓ | ✓ | ✓ |
| **External rail** | ✓ | ✓ | via ledger |

Every move outside the ledger is still recorded in it.
