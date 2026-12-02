import type { PaymentMethod, RepairStatus } from './common'

export interface RepairTicketInput {
  id?: string | null
  customerId: string
  deviceName: string
  deviceSerial?: string | null
  reportedIssue: string
  technicianNotes?: string | null
  estimatedCost: number
  laborFee: number
  depositPaid: number
}

export interface RepairPartInput {
  repairTicketId: string
  productId: string
  quantity: number
}

export interface RepairPartRecord {
  id: string
  repairTicketId: string
  productId: string
  productNameSnapshot: string
  quantity: number
  unitPurchasePrice: number
  unitSellingPrice: number
  createdAt: string
}

export interface RepairTicketRecord {
  id: string
  ticketNumber: number
  customerId: string
  customerName: string
  customerPhone: string
  deviceName: string
  deviceSerial?: string | null
  reportedIssue: string
  technicianNotes?: string | null
  status: RepairStatus
  estimatedCost: number
  laborFee: number
  depositPaid: number
  settlementPaidAmount: number
  partsTotal: number
  receivedAt: string
  completedAt?: string | null
  deliveredAt?: string | null
  updatedAt: string
  parts: RepairPartRecord[]
}

export interface RepairSettlementInput {
  ticketId: string
  laborFee: number
  settlementPaidAmount: number
  paymentMethod: PaymentMethod
  technicianNotes?: string | null
}
