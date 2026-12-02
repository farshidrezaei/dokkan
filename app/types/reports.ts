export interface ExpenseInput {
  category: string
  title: string
  amount: number
  notes?: string | null
  expenseDate: string
}

export interface UpdateExpenseInput extends ExpenseInput {
  id: string
}

export interface InventoryValuationSummary {
  totalProductsCount: number
  totalStockUnits: number
  totalCostValue: number
  totalRetailValue: number
}

export interface TopSellingProductStat {
  productId: string
  productName: string
  totalQuantitySold: number
  totalRevenue: number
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
