import { formatJalaliReadableDate } from '~/utils/jalaliDate'

export function resolveLedgerKindTranslationKey(kind: string): string {
  if (kind === 'payment') {
    return 'customers.ledger.paymentEntry'
  }
  if (kind === 'charge') {
    return 'customers.ledger.chargeEntry'
  }
  if (kind === 'repair_credit') {
    return 'customers.ledger.repairCreditEntry'
  }
  if (kind === 'sale_credit') {
    return 'customers.ledger.saleCreditEntry'
  }
  return 'customers.ledger.saleVoidReversalEntry'
}

export function formatIsoToJalaliDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}
