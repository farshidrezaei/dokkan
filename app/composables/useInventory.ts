import type {
  BulkPricePreviewItem,
  BulkPriceUpdateInput,
  BulkPriceUpdateResult,
  CategoryRecord,
  CreatePurchaseInvoiceInput,
  PagedResult,
  PriceHistoryRecord,
  ProductInput,
  ProductRecord,
  ProductSearchFilter,
  PurchaseInvoiceRecord,
  StockMovementRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useInventory() {
  const categories = ref<CategoryRecord[]>([])
  const products = ref<ProductRecord[]>([])
  const totalProductsCount = ref(0)
  const isLoading = ref(false)

  async function refreshInventory(includeArchived = false): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const [loadedCategories, loadedProducts] = await Promise.all([
        invokeBackendCommand<CategoryRecord[]>('list_categories'),
        invokeBackendCommand<ProductRecord[]>('list_products', { includeArchived })
      ])
      categories.value = loadedCategories
      products.value = loadedProducts
      totalProductsCount.value = loadedProducts.length
    } finally {
      isLoading.value = false
    }
  }

  async function searchProducts(filter: ProductSearchFilter): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    isLoading.value = true
    try {
      const [loadedCategories, result] = await Promise.all([
        categories.value.length === 0
          ? invokeBackendCommand<CategoryRecord[]>('list_categories')
          : Promise.resolve(categories.value),
        invokeBackendCommand<PagedResult<ProductRecord>>('search_products', { filter })
      ])
      categories.value = loadedCategories
      products.value = result.items
      totalProductsCount.value = result.totalCount
    } finally {
      isLoading.value = false
    }
  }

  async function createCategory(name: string): Promise<CategoryRecord> {
    const created = await invokeBackendCommand<CategoryRecord>('create_category', { name })
    categories.value = [...categories.value, created]
    return created
  }

  async function renameCategory(categoryId: string, name: string): Promise<CategoryRecord> {
    const updated = await invokeBackendCommand<CategoryRecord>('rename_category', {
      input: { categoryId, name }
    })
    await refreshInventory()
    return updated
  }

  async function deleteCategory(categoryId: string): Promise<void> {
    await invokeBackendCommand<void>('delete_category', { categoryId })
    await refreshInventory()
  }

  async function saveProduct(input: ProductInput): Promise<ProductRecord> {
    const saved = await invokeBackendCommand<ProductRecord>('save_product', { input })
    await refreshInventory()
    return saved
  }

  async function setProductArchived(productId: string, isArchived: boolean): Promise<void> {
    await invokeBackendCommand<void>('set_product_archived', { productId, isArchived })
    await refreshInventory()
  }

  async function findProductByBarcode(barcode: string): Promise<ProductRecord | null> {
    if (!isTauriRuntime()) {
      return null
    }
    return invokeBackendCommand<ProductRecord | null>('find_product_by_barcode', { barcode })
  }

  async function previewBulkPriceUpdate(
    input: BulkPriceUpdateInput
  ): Promise<BulkPricePreviewItem[]> {
    return invokeBackendCommand<BulkPricePreviewItem[]>('preview_bulk_price_update', { input })
  }

  async function applyBulkPriceUpdate(
    input: BulkPriceUpdateInput
  ): Promise<BulkPriceUpdateResult> {
    const result = await invokeBackendCommand<BulkPriceUpdateResult>('apply_bulk_price_update', {
      input
    })
    await refreshInventory()
    return result
  }

  async function listPriceHistory(productId: string): Promise<PriceHistoryRecord[]> {
    return invokeBackendCommand<PriceHistoryRecord[]>('list_price_history', { productId })
  }

  async function listStockMovements(productId: string): Promise<StockMovementRecord[]> {
    return invokeBackendCommand<StockMovementRecord[]>('list_stock_movements', { productId })
  }

  async function createPurchaseInvoice(
    input: CreatePurchaseInvoiceInput
  ): Promise<PurchaseInvoiceRecord> {
    const created = await invokeBackendCommand<PurchaseInvoiceRecord>('create_purchase_invoice', {
      input
    })
    await refreshInventory()
    return created
  }

  async function listPurchaseInvoices(): Promise<PurchaseInvoiceRecord[]> {
    if (!isTauriRuntime()) return []
    return invokeBackendCommand<PurchaseInvoiceRecord[]>('list_purchase_invoices', { limit: 30 })
  }

  return {
    categories,
    products,
    totalProductsCount,
    isLoading,
    refreshInventory,
    searchProducts,
    createCategory,
    renameCategory,
    deleteCategory,
    saveProduct,
    setProductArchived,
    findProductByBarcode,
    previewBulkPriceUpdate,
    applyBulkPriceUpdate,
    listPriceHistory,
    listStockMovements,
    createPurchaseInvoice,
    listPurchaseInvoices
  }
}
