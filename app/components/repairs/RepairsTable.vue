<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import { RepairStatus, type RepairTicketRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const PAGE_SIZE = 20

const props = defineProps<{
  tickets: RepairTicketRecord[]
  totalCount: number
  isLoading: boolean
}>()

const page = defineModel<number>('page', { default: 1 })

const emit = defineEmits<{
  addTicket: []
  copyPhone: [phone: string]
  openDetails: [ticket: RepairTicketRecord]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const statusLabelMap: Record<RepairStatus, string> = {
  [RepairStatus.Received]: 'repairs.statuses.received',
  [RepairStatus.Diagnosing]: 'repairs.statuses.diagnosing',
  [RepairStatus.InRepair]: 'repairs.statuses.inRepair',
  [RepairStatus.ReadyForPickup]: 'repairs.statuses.readyForPickup',
  [RepairStatus.Delivered]: 'repairs.statuses.delivered',
  [RepairStatus.Cancelled]: 'repairs.statuses.cancelled'
}

const statusBadgeColorMap: Record<RepairStatus, 'neutral' | 'info' | 'warning' | 'success' | 'error'> = {
  [RepairStatus.Received]: 'neutral',
  [RepairStatus.Diagnosing]: 'info',
  [RepairStatus.InRepair]: 'warning',
  [RepairStatus.ReadyForPickup]: 'success',
  [RepairStatus.Delivered]: 'neutral',
  [RepairStatus.Cancelled]: 'error'
}

const repairColumns = computed<TableColumn<RepairTicketRecord>[]>(() => [
  { accessorKey: 'ticketNumber', header: t('repairs.table.ticketNumber') },
  { accessorKey: 'deviceName', header: t('repairs.table.device') },
  { accessorKey: 'customerName', header: t('repairs.table.customer') },
  { accessorKey: 'status', header: t('repairs.table.status') },
  {
    id: 'totalCost',
    header: t('repairs.table.totalCost'),
    meta: { class: { th: 'text-end', td: 'text-end font-bold dk-tabular-numbers' } }
  },
  {
    id: 'actions',
    header: t('repairs.table.actions'),
    meta: { class: { th: 'text-end', td: 'text-end' } }
  }
])
</script>

<template>
  <div v-if="props.isLoading" class="flex flex-col gap-3">
    <USkeleton class="h-14 w-full rounded-xl" />
    <USkeleton class="h-14 w-full rounded-xl" />
    <USkeleton class="h-14 w-full rounded-xl" />
  </div>

  <UEmpty
    v-else-if="props.tickets.length === 0"
    icon="i-lucide-wrench"
    :title="$t('repairs.emptyTitle')"
    :description="$t('repairs.emptyDescription')"
    :actions="[{ icon: 'i-lucide-plus', label: $t('repairs.newTicketButton'), onClick: () => emit('addTicket') }]"
  />

  <UCard v-else :ui="{ body: 'p-0 sm:p-0' }">
    <UTable :data="props.tickets" :columns="repairColumns">
      <template #ticketNumber-cell="{ row }">
        <span class="font-bold dk-tabular-numbers">
          {{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(row.original.ticketNumber) }}
        </span>
      </template>

      <template #deviceName-cell="{ row }">
        <div class="font-bold">{{ row.original.deviceName }}</div>
        <div class="text-xs text-[var(--dk-muted)] truncate max-w-xs">{{ row.original.reportedIssue }}</div>
      </template>

      <template #customerName-cell="{ row }">
        <div>{{ row.original.customerName }}</div>
        <div class="text-xs text-[var(--dk-muted)] dk-tabular-numbers">{{ formatPersianDigits(row.original.customerPhone) }}</div>
      </template>

      <template #status-cell="{ row }">
        <UBadge :color="statusBadgeColorMap[row.original.status]" variant="subtle" size="md">
          {{ $t(statusLabelMap[row.original.status]) }}
        </UBadge>
      </template>

      <template #totalCost-cell="{ row }">
        {{ formatPersianCurrency(row.original.laborFee + row.original.partsTotal) }}
        <span class="text-xs font-normal text-[var(--dk-muted)]">{{ $t(configurationStore.currencyLabelKey) }}</span>
      </template>

      <template #actions-cell="{ row }">
        <div class="flex items-center justify-end gap-1.5">
          <UButton variant="outline" color="neutral" size="sm" icon="i-lucide-phone-call" @click="emit('copyPhone', row.original.customerPhone)">
            {{ $t('common.actions.copy') }}
          </UButton>
          <UButton color="primary" size="sm" @click="emit('openDetails', row.original)">
            {{ $t('common.actions.details') }}
          </UButton>
        </div>
      </template>
    </UTable>

    <div v-if="props.totalCount > PAGE_SIZE" class="flex justify-center p-3 border-t border-[var(--dk-border)]">
      <UPagination v-model:page="page" :total="props.totalCount" :items-per-page="PAGE_SIZE" />
    </div>
  </UCard>
</template>
