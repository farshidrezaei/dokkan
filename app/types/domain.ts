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
  Monthly = 'monthly'
}

export enum ConfirmationTier {
  Standard = 'standard',
  Hold = 'hold',
  Keyword = 'keyword'
}

export interface ThemeColorTokens {
  background: string
  surface: string
  surfaceElevated: string
  border: string
  foreground: string
  muted: string
  primary: string
  primaryForeground: string
  accent: string
}

export interface ShopConfiguration {
  shopName: string
  phoneNumber: string
  address: string
  currencyUnit: CurrencyUnit
  hasRepairsModule: boolean
  stalePriceThresholdDays: number
  printPaperProfile: PrintPaperProfile
  backupDirectoryPath: string
  backupRetentionWeeks: number
  themeMode: ThemeMode
  customThemeTokens?: ThemeColorTokens | null
  autoLockMinutes: number
  isInitialized: boolean
}

export interface BootstrapState {
  configuration: ShopConfiguration
  isLocked: boolean
  hasWeeklyBackup: boolean
}

export interface CategoryRecord {
  id: string
  name: string
  sortOrder: number
  createdAt: string
}

export interface RenameCategoryInput {
  categoryId: string
  name: string
}

export interface ProductRecord {
  id: string
  categoryId?: string | null
  categoryName?: string | null
  sku?: string | null
  barcode?: string | null
  name: string
  unit: string
  purchasePrice: number
  sellingPrice: number
  stockQuantity: number
  minimumStockAlert: number
  customAttributes: Record<string, string>
  priceUpdatedAt: string
  isPriceStale: boolean
  isLowStock: boolean
  isArchived: boolean
  createdAt: string
  updatedAt: string
}

export interface ProductInput {
  id?: string | null
  categoryId?: string | null
  sku?: string | null
  barcode?: string | null
  name: string
  unit: string
  purchasePrice: number
  sellingPrice: number
  stockQuantity: number
  minimumStockAlert: number
  customAttributes: Record<string, string>
}

export interface BulkPriceUpdateInput {
  categoryId?: string | null
  percentageChange: number
  roundingStrategy: PriceRoundingStrategy
  shouldOnlyUpdateStale: boolean
}

export interface BulkPricePreviewItem {
  productId: string
  productName: string
  currentSellingPrice: number
  adjustedSellingPrice: number
}

export interface BulkPriceUpdateResult {
  updatedCount: number
}

export interface PriceHistoryRecord {
  id: string
  productId: string
  previousSellingPrice: number
  newSellingPrice: number
  changeReason: string
  createdAt: string
}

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

export interface ExpenseInput {
  category: string
  title: string
  amount: number
  notes?: string | null
  expenseDate: string
}

export interface ExpenseRecord {
  id: string
  category: string
  title: string
  amount: number
  notes?: string | null
  expenseDate: string
  createdAt: string
}

export interface CashflowSeriesPoint {
  label: string
  incomeAmount: number
  expenseAmount: number
}

export interface CashflowReport {
  totalSalesIncome: number
  totalRepairIncome: number
  totalExpenses: number
  estimatedGrossProfit: number
  netCashflow: number
  series: CashflowSeriesPoint[]
}

export interface DashboardSummary {
  todaySalesTotal: number
  todayExpensesTotal: number
  readyRepairsCount: number
  stalePricesCount: number
  lowStockCount: number
  isWeeklyBackupHealthy: boolean
}

export interface BackupRecord {
  id: string
  filePath: string
  fileName: string
  fileSizeBytes: number
  backupKind: string
  jalaliWeekKey: string
  createdAt: string
}

export interface CustomerHistory {
  customer: CustomerRecord
  ledgerEntries: CustomerLedgerEntryRecord[]
  recentSales: SaleRecord[]
  repairTickets: RepairTicketRecord[]
}

export interface ApplicationErrorPayload {
  code: string
  translationKey: string
  details?: string
}
