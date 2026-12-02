<script setup lang="ts">
import type { TableColumn, TabsItem } from '@nuxt/ui'
import type { ProductRecord } from '~/types/domain'
import { useBarcodeScanner } from '~/composables/useBarcodeScanner'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const enum InventoryTab {
  Products = 'products',
  Categories = 'categories'
}

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const {
  categories,
  products,
  isLoading,
  refreshInventory,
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
const isCreatingCategory = ref(false)

const isProductModalOpen = ref(false)
const editingProduct = ref<ProductRecord | null>(null)
const scannedInitialBarcode = ref<string | null>(null)
const isBulkModalOpen = ref(false)

const inventoryTabs = computed<TabsItem[]>(() => [
  {
    label: t('inventory.tabs.products'),
    value: InventoryTab.Products,
    icon: 'i-lucide-package'
  },
  {
    label: t('inventory.tabs.categories'),
    value: InventoryTab.Categories,
    icon: 'i-lucide-folder-tree'
  }
])

onMounted(() => {
  void refreshInventory(shouldShowArchived.value)
})

watch(shouldShowArchived, (value) => {
  void refreshInventory(value)
})

const filteredProducts = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  return products.value.filter((product) => {
    if (selectedCategoryId.value && product.categoryId !== selectedCategoryId.value) {
      return false
    }
    if (shouldShowStaleOnly.value && !product.isPriceStale) {
      return false
    }
    if (shouldShowLowStockOnly.value && !product.isLowStock) {
      return false
    }
    if (!query) {
      return true
    }
    return (
      product.name.toLowerCase().includes(query) ||
      (product.sku ?? '').toLowerCase().includes(query) ||
      (product.barcode ?? '').toLowerCase().includes(query)
    )
  })
})

const productColumns = computed<TableColumn<ProductRecord>[]>(() => [
  { accessorKey: 'name', header: t('inventory.table.product') },
  { accessorKey: 'categoryName', header: t('inventory.table.category') },
  {
    accessorKey: 'purchasePrice',
    header: t('inventory.table.purchasePrice'),
    meta: { class: { th: 'text-end', td: 'text-end text-[var(--dk-muted)] dk-tabular-numbers' } }
  },
  {
    accessorKey: 'sellingPrice',
    header: t('inventory.table.sellingPrice'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold dk-tabular-numbers' } }
  },
  {
    accessorKey: 'stockQuantity',
    header: t('inventory.table.stock'),
    meta: { class: { th: 'text-center', td: 'text-center dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('inventory.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])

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
  if (isProductModalOpen.value || isBulkModalOpen.value) {
    return
  }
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
  if (selectedCategoryId.value === categoryId) {
    selectedCategoryId.value = ''
  }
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
    notifyUndoable(
      nextArchived ? 'inventory.archiveSuccess' : 'inventory.restoreSuccess',
      async () => {
        await setProductArchived(product.id, !nextArchived)
      }
    )
  } catch (error) {
    notifyError(error)
  }
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="inventory.title">
      <template #actions>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-percent" @click="isBulkModalOpen = true">
          {{ $t('inventory.bulkPriceUpdate') }}
        </UButton>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openNewProductModal">
          {{ $t('inventory.addProduct') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UTabs
      v-model="activeTab"
      :items="inventoryTabs"
      :content="false"
      variant="pill"
      size="lg"
    />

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
      <UInput
        v-model="searchQuery"
        size="xl"
        icon="i-lucide-search"
        :placeholder="$t('inventory.searchPlaceholder')"
        class="w-full"
      />

      <div class="flex flex-wrap items-center gap-2">
        <UButton
          size="md"
          :variant="selectedCategoryId === '' ? 'solid' : 'outline'"
          :color="selectedCategoryId === '' ? 'primary' : 'neutral'"
          @click="selectedCategoryId = ''"
        >
          {{ $t('common.labels.all') }}
        </UButton>
        <UButton
          v-for="category in categories"
          :key="category.id"
          size="md"
          :variant="selectedCategoryId === category.id ? 'solid' : 'outline'"
          :color="selectedCategoryId === category.id ? 'primary' : 'neutral'"
          @click="selectedCategoryId = category.id"
        >
          {{ category.name }}
        </UButton>

        <div class="ms-auto flex flex-wrap items-center gap-4">
          <USwitch v-model="shouldShowStaleOnly" :label="$t('inventory.showStaleOnly')" />
          <USwitch v-model="shouldShowLowStockOnly" :label="$t('inventory.showLowStockOnly')" />
          <USwitch v-model="shouldShowArchived" :label="$t('inventory.showArchived')" />
        </div>
      </div>

      <div v-if="isLoading" class="flex flex-col gap-3">
        <USkeleton class="h-14 w-full rounded-xl" />
        <USkeleton class="h-14 w-full rounded-xl" />
        <USkeleton class="h-14 w-full rounded-xl" />
      </div>

      <UEmpty
        v-else-if="filteredProducts.length === 0"
        icon="i-lucide-package"
        :title="$t('inventory.emptyTitle')"
        :description="$t('inventory.emptyDescription')"
        :actions="[{ icon: 'i-lucide-plus', label: $t('inventory.addProduct'), onClick: openNewProductModal }]"
      />

      <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
        <UTable :data="filteredProducts" :columns="productColumns">
          <template #name-cell="{ row }">
            <div class="font-bold">{{ row.original.name }}</div>
            <div class="flex flex-wrap items-center gap-2 mt-1">
              <span v-if="row.original.barcode" class="text-xs text-[var(--dk-muted)] dk-tabular-numbers">
                {{ row.original.barcode }}
              </span>
              <UBadge v-if="row.original.isPriceStale" color="warning" variant="subtle" size="sm">
                {{ $t('inventory.stalePriceBadge') }}
              </UBadge>
              <UBadge v-if="row.original.isLowStock" color="error" variant="subtle" size="sm">
                {{ $t('inventory.lowStockBadge') }}
              </UBadge>
            </div>
          </template>

          <template #categoryName-cell="{ row }">
            <span class="text-[var(--dk-muted)]">
              {{ row.original.categoryName || $t('inventory.form.noCategory') }}
            </span>
          </template>

          <template #purchasePrice-cell="{ row }">
            {{ formatPersianCurrency(row.original.purchasePrice) }}
          </template>

          <template #sellingPrice-cell="{ row }">
            {{ formatPersianCurrency(row.original.sellingPrice) }}
            <span class="text-xs font-normal text-[var(--dk-muted)]">
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </template>

          <template #stockQuantity-cell="{ row }">
            {{ formatPersianDigits(row.original.stockQuantity) }} {{ row.original.unit }}
          </template>

          <template #actions-cell="{ row }">
            <div class="flex items-center justify-end gap-2">
              <UButton
                variant="outline"
                color="neutral"
                size="md"
                icon="i-lucide-pencil"
                @click="openEditProductModal(row.original)"
              >
                {{ $t('common.actions.edit') }}
              </UButton>
              <UButton
                variant="ghost"
                color="neutral"
                size="md"
                :icon="row.original.isArchived ? 'i-lucide-rotate-ccw' : 'i-lucide-archive'"
                :aria-label="row.original.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
                @click="handleToggleArchive(row.original)"
              />
            </div>
          </template>
        </UTable>
      </UCard>
    </template>

    <InventoryProductFormModal
      v-model:open="isProductModalOpen"
      :product="editingProduct"
      :initial-barcode="scannedInitialBarcode"
      :categories="categories"
      @saved="refreshInventory(shouldShowArchived)"
    />

    <InventoryBulkPriceUpdateModal
      v-model:open="isBulkModalOpen"
      :categories="categories"
      @applied="refreshInventory(shouldShowArchived)"
    />
  </div>
</template>
