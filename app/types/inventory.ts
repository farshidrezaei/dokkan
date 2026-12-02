import type { PriceRoundingStrategy } from './common'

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
