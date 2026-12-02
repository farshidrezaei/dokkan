import type { PaymentMethod, SaleStatus } from './common'

export interface SaleItemInput {
  productId: string
  quantity: number
  unitSellingPrice: number
}

export interface CreateSaleInput {
  customerId?: string | null
  items: SaleItemInput[]
  discountAmount: number
  paidAmount: number
  paymentMethod: PaymentMethod
  notes?: string | null
}

export interface SaleItemRecord {
  id: string
  productId: string
  productNameSnapshot: string
  quantity: number
  unitPurchasePrice: number
  unitSellingPrice: number
  lineTotal: number
}

export interface SaleRecord {
  id: string
  invoiceNumber: number
  customerId?: string | null
  customerName?: string | null
  subtotalAmount: number
  discountAmount: number
  totalAmount: number
  paidAmount: number
  paymentMethod: PaymentMethod
  status: SaleStatus
  notes?: string | null
  createdAt: string
  items: SaleItemRecord[]
}
