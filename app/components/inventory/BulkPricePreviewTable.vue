<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { BulkPricePreviewItem } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency } from '~/utils/persianNumbers'

defineProps<{
  items: BulkPricePreviewItem[]
  isLoading: boolean
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const previewColumns = computed<TableColumn<BulkPricePreviewItem>[]>(() => [
  { accessorKey: 'productName', header: t('inventory.table.product') },
  {
    accessorKey: 'currentSellingPrice',
    header: t('inventory.bulkModal.beforePrice'),
    meta: { class: { th: 'text-end', td: 'text-end text-[var(--dk-muted)] dk-tabular-numbers' } }
  },
  {
    accessorKey: 'adjustedSellingPrice',
    header: t('inventory.bulkModal.afterPrice'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold text-[var(--dk-success)] dk-tabular-numbers' } }
  }
])
</script>

<template>
  <div v-if="isLoading" class="flex flex-col gap-2">
    <USkeleton class="h-10 w-full" />
    <USkeleton class="h-10 w-full" />
    <USkeleton class="h-10 w-full" />
  </div>

  <div
    v-else-if="items.length > 0"
    class="w-full min-w-0 border border-[var(--dk-border)] rounded-xl overflow-x-auto max-h-60 overflow-y-auto"
  >
    <UTable :data="items" :columns="previewColumns" sticky>
      <template #currentSellingPrice-cell="{ row }">
        {{ formatPersianCurrency(row.original.currentSellingPrice) }}
      </template>
      <template #adjustedSellingPrice-cell="{ row }">
        {{ formatPersianCurrency(row.original.adjustedSellingPrice) }}
        {{ $t(configurationStore.currencyLabelKey) }}
      </template>
    </UTable>
  </div>

  <UEmpty v-else icon="i-lucide-percent" :title="$t('common.empty.noResults')" variant="subtle" />
</template>
