<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import type { ProductRecord } from '~/types/domain'
import { useBarcodeScanner } from '~/composables/useBarcodeScanner'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { downloadCsvFile } from '~/utils/csvExport'

const enum InventoryTab {
  Products = 'products',
  Categories = 'categories'
}

const PAGE_SIZE = 25

const { t } = useI18n()
const {
  categories,
  products,
  totalProductsCount,
  isLoading,
  searchProducts,
  createCategory,
  renameCategory,
  deleteCategory,
  findProductByBarcode,
  setProductArchived
} = useInventory()
const { notifySuccess, notifyUndoable, notifyError } = useApplicationNotifications()

const activeTab = ref<string>(InventoryTab.Products)
const searchQuery = ref('')
const selectedCategoryId = ref('')
const shouldShowStaleOnly = ref(false)
const shouldShowLowStockOnly = ref(false)
const shouldShowArchived = ref(false)
const currentPage = ref(1)
const isCreatingCategory = ref(false)

const isProductModalOpen = ref(false)
const editingProduct = ref<ProductRecord | null>(null)
const scannedInitialBarcode = ref<string | null>(null)
const isBulkModalOpen = ref(false)
const isPurchaseInvoiceModalOpen = ref(false)

const inventoryTabs = computed<TabsItem[]>(() => [
  { label: t('inventory.tabs.products'), value: InventoryTab.Products, icon: 'i-lucide-package' },
  { label: t('inventory.tabs.categories'), value: InventoryTab.Categories, icon: 'i-lucide-folder-tree' }
])

async function loadFilteredInventory(): Promise<void> {
  await searchProducts({
    includeArchived: shouldShowArchived.value,
    searchQuery: searchQuery.value.trim() || null,
    categoryId: selectedCategoryId.value || null,
    onlyStalePrices: shouldShowStaleOnly.value,
    onlyLowStock: shouldShowLowStockOnly.value,
    inStockOnly: false,
    limit: PAGE_SIZE,
    offset: (currentPage.value - 1) * PAGE_SIZE
  })
}

onMounted(() => {
  void loadFilteredInventory()
})

watch(
  [searchQuery, selectedCategoryId, shouldShowStaleOnly, shouldShowLowStockOnly, shouldShowArchived],
  () => {
    currentPage.value = 1
    void loadFilteredInventory()
  }
)

watch(currentPage, () => {
  void loadFilteredInventory()
})

function openNewProductModal(): void {
  editingProduct.value = null
  isProductModalOpen.value = true
}

function openEditProductModal(product: ProductRecord): void {
  scannedInitialBarcode.value = null
  editingProduct.value = product
  isProductModalOpen.value = true
}

useBarcodeScanner(async (barcodeValue) => {
  if (isProductModalOpen.value || isBulkModalOpen.value) return
  const matched = await findProductByBarcode(barcodeValue)
  if (matched) {
    openEditProductModal(matched)
    return
  }
  scannedInitialBarcode.value = barcodeValue
  editingProduct.value = null
  isProductModalOpen.value = true
})

async function handleCreateCategory(name: string): Promise<void> {
  isCreatingCategory.value = true
  try {
    await createCategory(name)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isCreatingCategory.value = false
  }
}

async function handleRenameCategory(payload: { categoryId: string; name: string }): Promise<void> {
  try {
    await renameCategory(payload.categoryId, payload.name)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  }
}

async function handleDeleteCategory(categoryId: string): Promise<void> {
  if (selectedCategoryId.value === categoryId) selectedCategoryId.value = ''
  try {
    await deleteCategory(categoryId)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  }
}

function handleSelectCategoryFromTab(categoryId: string): void {
  selectedCategoryId.value = categoryId
  activeTab.value = InventoryTab.Products
}

async function handleToggleArchive(product: ProductRecord): Promise<void> {
  const nextArchived = !product.isArchived
  try {
    await setProductArchived(product.id, nextArchived)
    notifyUndoable(nextArchived ? 'inventory.archiveSuccess' : 'inventory.restoreSuccess', async () => {
      await setProductArchived(product.id, !nextArchived)
    })
  } catch (error) {
    notifyError(error)
  }
}

function handleExportInventoryCsv(): void {
  downloadCsvFile(
    'dokkan-inventory',
    [
      t('inventory.table.product'),
      t('inventory.table.category'),
      t('inventory.table.purchasePrice'),
      t('inventory.table.sellingPrice'),
      t('inventory.table.stock'),
      t('inventory.form.barcodeLabel')
    ],
    products.value.map((p) => [
      p.name,
      p.categoryName || '',
      p.purchasePrice,
      p.sellingPrice,
      p.stockQuantity,
      p.barcode || ''
    ])
  )
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="inventory.title">
      <template #actions>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-download" @click="handleExportInventoryCsv">
          {{ $t('common.actions.exportCsv') }}
        </UButton>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-clipboard-plus" @click="isPurchaseInvoiceModalOpen = true">
          {{ $t('inventory.purchaseInvoice.button') }}
        </UButton>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-percent" @click="isBulkModalOpen = true">
          {{ $t('inventory.bulkPriceUpdate') }}
        </UButton>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openNewProductModal">
          {{ $t('inventory.addProduct') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UTabs v-model="activeTab" :items="inventoryTabs" :content="false" variant="pill" size="lg" />

    <InventoryCategoryManagementPanel
      v-if="activeTab === InventoryTab.Categories"
      :categories="categories"
      :products="products"
      :is-loading="isLoading"
      :is-creating="isCreatingCategory"
      @create-category="handleCreateCategory"
      @rename-category="handleRenameCategory"
      @delete-category="handleDeleteCategory"
      @select-category="handleSelectCategoryFromTab"
    />

    <template v-else>
      <InventoryProductsToolbar
        v-model:search-query="searchQuery"
        v-model:selected-category-id="selectedCategoryId"
        v-model:should-show-stale-only="shouldShowStaleOnly"
        v-model:should-show-low-stock-only="shouldShowLowStockOnly"
        v-model:should-show-archived="shouldShowArchived"
        :categories="categories"
      />

      <InventoryProductsTable
        v-model:page="currentPage"
        :products="products"
        :total-count="totalProductsCount"
        :is-loading="isLoading"
        @add-product="openNewProductModal"
        @edit-product="openEditProductModal"
        @toggle-archive="handleToggleArchive"
      />
    </template>

    <InventoryProductFormModal
      v-model:open="isProductModalOpen"
      :product="editingProduct"
      :initial-barcode="scannedInitialBarcode"
      :categories="categories"
      @saved="loadFilteredInventory()"
    />

    <InventoryBulkPriceUpdateModal
      v-model:open="isBulkModalOpen"
      :categories="categories"
      @applied="loadFilteredInventory()"
    />

    <InventoryPurchaseInvoiceModal
      v-model:open="isPurchaseInvoiceModalOpen"
      :products="products"
      @saved="loadFilteredInventory()"
    />
  </div>
</template>
