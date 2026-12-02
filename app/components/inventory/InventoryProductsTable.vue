<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { ProductRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const PAGE_SIZE = 25

const props = defineProps<{
  products: ProductRecord[]
  totalCount: number
  isLoading: boolean
}>()

const page = defineModel<number>('page', { default: 1 })

const emit = defineEmits<{
  addProduct: []
  editProduct: [product: ProductRecord]
  toggleArchive: [product: ProductRecord]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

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
</script>

<template>
  <div v-if="isLoading" class="flex flex-col gap-3">
    <USkeleton class="h-14 w-full rounded-xl" />
    <USkeleton class="h-14 w-full rounded-xl" />
    <USkeleton class="h-14 w-full rounded-xl" />
  </div>

  <UEmpty
    v-else-if="products.length === 0"
    icon="i-lucide-package"
    :title="$t('inventory.emptyTitle')"
    :description="$t('inventory.emptyDescription')"
    :actions="[{ icon: 'i-lucide-plus', label: $t('inventory.addProduct'), onClick: () => emit('addProduct') }]"
  />

  <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
    <UTable :data="props.products" :columns="productColumns">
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
            @click="emit('editProduct', row.original)"
          >
            {{ $t('common.actions.edit') }}
          </UButton>
          <UButton
            variant="ghost"
            color="neutral"
            size="md"
            :icon="row.original.isArchived ? 'i-lucide-rotate-ccw' : 'i-lucide-archive'"
            :aria-label="row.original.isArchived ? $t('common.actions.restoreArchive') : $t('common.actions.archive')"
            @click="emit('toggleArchive', row.original)"
          />
        </div>
      </template>
    </UTable>
    <div v-if="props.totalCount > PAGE_SIZE" class="flex justify-center p-3 border-t border-[var(--dk-border)]">
      <UPagination v-model:page="page" :total="props.totalCount" :items-per-page="PAGE_SIZE" />
    </div>
  </UCard>
</template>
