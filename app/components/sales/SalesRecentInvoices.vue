<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import { SaleStatus, type SaleRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { downloadCsvFile } from '~/utils/csvExport'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const PAGE_SIZE = 15

const props = defineProps<{
  sales: SaleRecord[]
  totalCount: number
  isLoading: boolean
}>()

const page = defineModel<number>('page', { default: 1 })
const searchQuery = defineModel<string>('searchQuery', { default: '' })

const emit = defineEmits<{
  'print-sale': [sale: SaleRecord]
  'request-void': [sale: SaleRecord]
  'request-return': [sale: SaleRecord]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const invoiceColumns = computed<TableColumn<SaleRecord>[]>(() => [
  { accessorKey: 'invoiceNumber', header: t('invoices.table.invoiceNumber') },
  { accessorKey: 'customerName', header: t('invoices.table.customer') },
  {
    accessorKey: 'totalAmount',
    header: t('invoices.table.totalAmount'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold dk-tabular-numbers' } }
  },
  {
    accessorKey: 'paidAmount',
    header: t('invoices.table.paidAmount'),
    meta: { class: { th: 'text-end', td: 'text-end text-[var(--dk-muted)] dk-tabular-numbers' } }
  },
  { accessorKey: 'status', header: t('invoices.table.status') },
  { accessorKey: 'createdAt', header: t('invoices.table.date') },
  {
    id: 'actions',
    header: t('invoices.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}

function handleExportSalesCsv(): void {
  downloadCsvFile(
    'dokkan-sales',
    [
      t('invoices.table.invoiceNumber'),
      t('invoices.table.customer'),
      t('invoices.table.totalAmount'),
      t('invoices.table.paidAmount'),
      t('invoices.table.status'),
      t('invoices.table.date')
    ],
    props.sales.map((s) => [
      s.invoiceNumber,
      s.customerName || '',
      s.totalAmount,
      s.paidAmount,
      s.status === SaleStatus.Voided ? t('sales.statusVoided') : t('sales.statusCompleted'),
      formatDate(s.createdAt)
    ])
  )
}
</script>

<template>
  <section class="flex flex-col gap-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <UInput
        v-model="searchQuery"
        size="xl"
        icon="i-lucide-search"
        :placeholder="$t('sales.searchInvoicesPlaceholder')"
        class="flex-1 min-w-64"
      />
      <UButton variant="outline" color="neutral" size="lg" icon="i-lucide-download" @click="handleExportSalesCsv">
        {{ $t('common.actions.exportCsv') }}
      </UButton>
    </div>

    <div v-if="props.isLoading" class="flex flex-col gap-3">
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
      <USkeleton class="h-14 w-full rounded-xl" />
    </div>

    <UEmpty v-else-if="props.sales.length === 0" icon="i-lucide-receipt" :title="$t('common.empty.noResults')" variant="subtle" />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
      <UTable :data="props.sales" :columns="invoiceColumns">
        <template #invoiceNumber-cell="{ row }">
          <span class="font-bold dk-tabular-numbers">
            {{ $t('sales.invoicePrefix') }} {{ formatPersianDigits(row.original.invoiceNumber) }}
          </span>
        </template>

        <template #customerName-cell="{ row }">
          <span class="text-[var(--dk-muted)]">
            {{ row.original.customerName || $t('sales.walkInQuickSaleLabel') }}
          </span>
        </template>

        <template #totalAmount-cell="{ row }">
          {{ formatPersianCurrency(row.original.totalAmount) }}
          <span class="text-xs font-normal text-[var(--dk-muted)]">{{ $t(configurationStore.currencyLabelKey) }}</span>
        </template>

        <template #paidAmount-cell="{ row }">
          {{ formatPersianCurrency(row.original.paidAmount) }}
        </template>

        <template #status-cell="{ row }">
          <UBadge :color="row.original.status === SaleStatus.Voided ? 'error' : 'success'" variant="subtle" size="sm">
            {{ row.original.status === SaleStatus.Voided ? $t('sales.statusVoided') : $t('sales.statusCompleted') }}
          </UBadge>
        </template>

        <template #createdAt-cell="{ row }">
          <span class="text-sm text-[var(--dk-muted)] dk-tabular-numbers">{{ formatDate(row.original.createdAt) }}</span>
        </template>

        <template #actions-cell="{ row }">
          <div class="flex items-center justify-end gap-1.5">
            <UButton variant="outline" color="neutral" size="sm" icon="i-lucide-printer" @click="emit('print-sale', row.original)">
              {{ $t('common.actions.print') }}
            </UButton>
            <UButton
              v-if="row.original.status === SaleStatus.Completed"
              variant="outline"
              color="neutral"
              size="sm"
              icon="i-lucide-undo-2"
              @click="emit('request-return', row.original)"
            >
              {{ $t('sales.partialReturn.button') }}
            </UButton>
            <UButton
              v-if="row.original.status === SaleStatus.Completed"
              variant="ghost"
              color="error"
              size="sm"
              @click="emit('request-void', row.original)"
            >
              {{ $t('sales.voidInvoiceButton') }}
            </UButton>
          </div>
        </template>
      </UTable>

      <div v-if="props.totalCount > PAGE_SIZE" class="flex justify-center p-3 border-t border-[var(--dk-border)]">
        <UPagination v-model:page="page" :total="props.totalCount" :items-per-page="PAGE_SIZE" />
      </div>
    </UCard>
  </section>
</template>
