import type {
  BulkPricePreviewItem,
  BulkPriceUpdateInput,
  BulkPriceUpdateResult,
  CategoryRecord,
  PriceHistoryRecord,
  ProductInput,
  ProductRecord
} from '~/types/domain'
import { invokeBackendCommand, isTauriRuntime } from '~/composables/useTauriCommands'

export function useInventory() {
  const categories = ref<CategoryRecord[]>([])
  const products = ref<ProductRecord[]>([])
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

  return {
    categories,
    products,
    isLoading,
    refreshInventory,
    createCategory,
    renameCategory,
    deleteCategory,
    saveProduct,
    setProductArchived,
    findProductByBarcode,
    previewBulkPriceUpdate,
    applyBulkPriceUpdate,
    listPriceHistory
  }
}
