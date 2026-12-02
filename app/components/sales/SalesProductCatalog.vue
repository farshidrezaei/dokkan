<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { ProductRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  products: ProductRecord[]
  isLoading: boolean
  searchQuery: string
}>()

const emit = defineEmits<{
  'update:searchQuery': [value: string]
  'select-product': [product: ProductRecord]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const catalogColumns = computed<TableColumn<ProductRecord>[]>(() => [
  { accessorKey: 'name', header: t('inventory.table.product') },
  {
    accessorKey: 'sellingPrice',
    header: t('inventory.table.sellingPrice'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold text-[var(--dk-primary)] dk-tabular-numbers' } }
  },
  {
    accessorKey: 'stockQuantity',
    header: t('inventory.table.stock'),
    meta: { class: { th: 'text-center', td: 'text-center text-[var(--dk-muted)] dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('inventory.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])
</script>

<template>
  <section class="lg:col-span-7 flex flex-col gap-4 min-w-0">
    <UInput
      :model-value="props.searchQuery"
      size="xl"
      icon="i-lucide-scan-barcode"
      :placeholder="$t('sales.searchProductPlaceholder')"
      class="w-full"
      @update:model-value="emit('update:searchQuery', String($event ?? ''))"
    />

    <div v-if="props.isLoading" class="flex flex-col gap-3">
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
    </div>

    <UEmpty
      v-else-if="props.products.length === 0"
      icon="i-lucide-package-search"
      :title="$t('common.empty.noResults')"
    />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }" class="max-h-[30rem] overflow-y-auto">
      <UTable :data="props.products" :columns="catalogColumns" sticky>
        <template #name-cell="{ row }">
          <div class="flex items-center gap-2">
            <span class="font-bold">{{ row.original.name }}</span>
            <UBadge v-if="row.original.isPriceStale" color="warning" variant="subtle" size="xs">
              {{ $t('inventory.stalePriceBadge') }}
            </UBadge>
          </div>
        </template>

        <template #sellingPrice-cell="{ row }">
          {{ formatPersianCurrency(row.original.sellingPrice) }}
          <span class="text-xs font-normal text-[var(--dk-muted)]">{{ $t(configurationStore.currencyLabelKey) }}</span>
        </template>

        <template #stockQuantity-cell="{ row }">
          {{ formatPersianDigits(row.original.stockQuantity) }} {{ row.original.unit }}
        </template>

        <template #actions-cell="{ row }">
          <div class="flex justify-end">
            <UButton
              color="primary"
              variant="soft"
              size="sm"
              icon="i-lucide-plus"
              @click="emit('select-product', row.original)"
            >
              {{ $t('common.actions.add') }}
            </UButton>
          </div>
        </template>
      </UTable>
    </UCard>
  </section>
</template>
