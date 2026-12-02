import { describe, expect, it } from 'vitest'
import { formatIsoToJalaliDate, resolveLedgerKindTranslationKey } from '../../app/utils/customerLedgerLabels'

describe('customerLedgerLabels', () => {
  it('maps each ledger entry kind to its localized translation key', () => {
    expect(resolveLedgerKindTranslationKey('payment')).toBe('customers.ledger.paymentEntry')
    expect(resolveLedgerKindTranslationKey('charge')).toBe('customers.ledger.chargeEntry')
    expect(resolveLedgerKindTranslationKey('repair_credit')).toBe('customers.ledger.repairCreditEntry')
    expect(resolveLedgerKindTranslationKey('sale_credit')).toBe('customers.ledger.saleCreditEntry')
    expect(resolveLedgerKindTranslationKey('sale_void_reversal')).toBe(
      'customers.ledger.saleVoidReversalEntry'
    )
  })

  it('falls back to raw input when ISO date is invalid', () => {
    expect(formatIsoToJalaliDate('not-a-date')).toBe('not-a-date')
    expect(formatIsoToJalaliDate('2026-12-02T12:00:00Z')).not.toBe('2026-12-02T12:00:00Z')
  })
})
