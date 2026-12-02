<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { ExpenseRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatIsoToJalaliDate } from '~/utils/customerLedgerLabels'
import { formatPersianCurrency } from '~/utils/persianNumbers'

defineProps<{
  expenses: ExpenseRecord[]
}>()

const emit = defineEmits<{
  add: []
  edit: [expense: ExpenseRecord]
  delete: [expenseId: string]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const expenseColumns = computed<TableColumn<ExpenseRecord>[]>(() => [
  { accessorKey: 'title', header: t('reports.expensesTable.title') },
  { accessorKey: 'category', header: t('reports.expensesTable.category') },
  { accessorKey: 'expenseDate', header: t('reports.expensesTable.date') },
  {
    accessorKey: 'amount',
    header: t('reports.expensesTable.amount'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold text-[var(--dk-danger)] dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('reports.expensesTable.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])
</script>

<template>
  <section class="flex flex-col gap-3">
    <h2 class="text-lg font-bold">{{ $t('reports.expensesTitle') }}</h2>

    <UEmpty
      v-if="expenses.length === 0"
      icon="i-lucide-receipt"
      :title="$t('common.empty.noResults')"
      :actions="[{ icon: 'i-lucide-plus', label: $t('reports.addExpenseButton'), onClick: () => emit('add') }]"
    />

    <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
      <UTable :data="expenses" :columns="expenseColumns">
        <template #title-cell="{ row }">
          <span class="font-bold">{{ row.original.title }}</span>
        </template>

        <template #category-cell="{ row }">
          <UBadge color="neutral" variant="subtle" size="sm">{{ row.original.category }}</UBadge>
        </template>

        <template #expenseDate-cell="{ row }">
          <span class="text-sm text-[var(--dk-muted)] dk-tabular-numbers">
            {{ formatIsoToJalaliDate(row.original.expenseDate) }}
          </span>
        </template>

        <template #amount-cell="{ row }">
          {{ formatPersianCurrency(row.original.amount) }}
          <span class="text-xs font-normal text-[var(--dk-muted)]">{{ $t(configurationStore.currencyLabelKey) }}</span>
        </template>

        <template #actions-cell="{ row }">
          <div class="flex items-center justify-end gap-1.5">
            <UButton variant="ghost" color="neutral" size="sm" icon="i-lucide-pencil" @click="emit('edit', row.original)" />
            <UButton variant="ghost" color="error" size="sm" icon="i-lucide-trash-2" @click="emit('delete', row.original.id)" />
          </div>
        </template>
      </UTable>
    </UCard>
  </section>
</template>
