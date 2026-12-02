import type { RepairTicketRecord } from './repairs'
import type { SaleRecord } from './sales'

export interface CustomerRecord {
  id: string
  fullName: string
  phoneNumber: string
  secondaryPhone?: string | null
  notes?: string | null
  balance: number
  isArchived: boolean
  createdAt: string
  updatedAt: string
}

export interface CustomerInput {
  id?: string | null
  fullName: string
  phoneNumber: string
  secondaryPhone?: string | null
  notes?: string | null
}

export interface CustomerLedgerEntryRecord {
  id: string
  customerId: string
  entryKind: string
  amount: number
  referenceId?: string | null
  notes?: string | null
  createdAt: string
}

export interface CustomerLedgerAdjustmentInput {
  customerId: string
  entryKind: 'payment' | 'charge'
  amount: number
  notes?: string | null
}

export interface CustomerHistory {
  customer: CustomerRecord
  ledgerEntries: CustomerLedgerEntryRecord[]
  recentSales: SaleRecord[]
  repairTickets: RepairTicketRecord[]
}

export interface CustomerSearchResult {
  items: CustomerRecord[]
  totalCount: number
  totalReceivables: number
}
