export const UNSELECTED_OPTION_SENTINEL = '__none__'

export enum CurrencyUnit {
  Toman = 'toman',
  Rial = 'rial'
}

export enum ThemeMode {
  Light = 'light',
  Dark = 'dark',
  Custom = 'custom'
}

export enum PrintPaperProfile {
  Thermal80mm = 'thermal_80mm',
  A5 = 'a5',
  A4 = 'a4'
}

export enum RepairStatus {
  Received = 'received',
  Diagnosing = 'diagnosing',
  InRepair = 'in_repair',
  ReadyForPickup = 'ready_for_pickup',
  Delivered = 'delivered',
  Cancelled = 'cancelled'
}

export enum PaymentMethod {
  Cash = 'cash',
  CardTransfer = 'card_transfer',
  CreditLedger = 'credit_ledger'
}

export enum SaleStatus {
  Completed = 'completed',
  Voided = 'voided'
}

export enum PriceRoundingStrategy {
  None = 'none',
  Nearest1000 = 'nearest_1000',
  Nearest5000 = 'nearest_5000',
  Nearest10000 = 'nearest_10000'
}

export enum CashflowPeriod {
  Daily = 'daily',
  Weekly = 'weekly',
  Monthly = 'monthly',
  Yearly = 'yearly'
}

export enum ConfirmationTier {
  Standard = 'standard',
  Hold = 'hold',
  Keyword = 'keyword'
}

export interface ApplicationErrorPayload {
  code: string
  translationKey: string
  details?: string
}

export interface PagedResult<T> {
  items: T[]
  totalCount: number
}

export interface ProductSearchFilter {
  includeArchived: boolean
  searchQuery: string | null
  categoryId: string | null
  onlyStalePrices: boolean
  onlyLowStock: boolean
  inStockOnly: boolean
  limit: number
  offset: number
}

export interface CustomerSearchFilter {
  includeArchived: boolean
  searchQuery: string | null
  debtorsOnly: boolean
  limit: number
  offset: number
}

export interface RepairSearchFilter {
  searchQuery: string | null
  status: RepairStatus | null
  limit: number
  offset: number
}
