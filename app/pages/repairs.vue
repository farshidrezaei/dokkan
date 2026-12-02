<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { RepairStatus, type RepairTicketRecord } from '~/types/domain'
import { useRepairs } from '~/composables/useRepairs'
import { useCustomers } from '~/composables/useCustomers'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { downloadCsvFile } from '~/utils/csvExport'

const PAGE_SIZE = 20

const { t } = useI18n()
const { tickets, totalTicketsCount, isLoading, searchTickets } = useRepairs()
const { customers, refreshCustomers } = useCustomers()
const { products, refreshInventory } = useInventory()
const { notifySuccess } = useApplicationNotifications()

const searchQuery = ref('')
const selectedStatusFilter = ref<string>('all')
const currentPage = ref(1)
const isNewModalOpen = ref(false)
const editingTicket = ref<RepairTicketRecord | null>(null)
const selectedTicket = ref<RepairTicketRecord | null>(null)
const isDetailsModalOpen = ref(false)

async function loadFilteredTickets(): Promise<void> {
  await searchTickets({
    searchQuery: searchQuery.value.trim() || null,
    status: selectedStatusFilter.value === 'all' ? null : (selectedStatusFilter.value as RepairStatus),
    limit: PAGE_SIZE,
    offset: (currentPage.value - 1) * PAGE_SIZE
  })
}

onMounted(() => {
  void Promise.all([loadFilteredTickets(), refreshCustomers(), refreshInventory()])
})

watch([searchQuery, selectedStatusFilter], () => {
  currentPage.value = 1
  void loadFilteredTickets()
})

watch(currentPage, () => {
  void loadFilteredTickets()
})

const statusLabelMap: Record<RepairStatus, string> = {
  [RepairStatus.Received]: 'repairs.statuses.received',
  [RepairStatus.Diagnosing]: 'repairs.statuses.diagnosing',
  [RepairStatus.InRepair]: 'repairs.statuses.inRepair',
  [RepairStatus.ReadyForPickup]: 'repairs.statuses.readyForPickup',
  [RepairStatus.Delivered]: 'repairs.statuses.delivered',
  [RepairStatus.Cancelled]: 'repairs.statuses.cancelled'
}

const statusTabItems = computed<TabsItem[]>(() => [
  { label: t('common.labels.all'), value: 'all' },
  ...Object.entries(statusLabelMap).map(([statusValue, labelKey]) => ({
    label: t(labelKey),
    value: statusValue
  }))
])

function handleExportRepairsCsv(): void {
  downloadCsvFile(
    'dokkan-repairs',
    [t('print.numberLabel'), t('repairs.form.deviceNameLabel'), t('print.customerLabel'), t('common.labels.status'), t('repairs.form.laborFeeLabel')],
    tickets.value.map((item) => [
      item.ticketNumber,
      item.deviceName,
      item.customerName,
      t(statusLabelMap[item.status]),
      item.laborFee
    ])
  )
}

function openNewTicketModal(): void {
  editingTicket.value = null
  isNewModalOpen.value = true
}

function handleEditTicket(ticket: RepairTicketRecord): void {
  editingTicket.value = ticket
  isNewModalOpen.value = true
}

function openTicketDetails(ticket: RepairTicketRecord): void {
  selectedTicket.value = ticket
  isDetailsModalOpen.value = true
}

async function handleTicketSaved(): Promise<void> {
  await loadFilteredTickets()
  if (selectedTicket.value) {
    const refreshedMatch = tickets.value.find((item) => item.id === selectedTicket.value?.id)
    if (refreshedMatch) selectedTicket.value = refreshedMatch
  }
}

function handleTicketUpdated(updated: RepairTicketRecord): void {
  selectedTicket.value = updated
  void loadFilteredTickets()
}

async function copyPhone(phone: string): Promise<void> {
  if (!import.meta.client) return
  await navigator.clipboard.writeText(phone)
  notifySuccess('common.notifications.copied')
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="repairs.title">
      <template #actions>
        <UButton color="neutral" variant="outline" size="lg" icon="i-lucide-download" @click="handleExportRepairsCsv">
          {{ $t('common.actions.exportCsv') }}
        </UButton>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openNewTicketModal">
          {{ $t('repairs.newTicketButton') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UInput v-model="searchQuery" size="xl" icon="i-lucide-search" :placeholder="$t('repairs.searchPlaceholder')" class="w-full" />

    <UTabs v-model="selectedStatusFilter" :items="statusTabItems" :content="false" variant="pill" size="lg" class="overflow-x-auto" />

    <RepairsTable
      v-model:page="currentPage"
      :tickets="tickets"
      :total-count="totalTicketsCount"
      :is-loading="isLoading"
      @add-ticket="openNewTicketModal"
      @copy-phone="copyPhone"
      @open-details="openTicketDetails"
    />

    <RepairsRepairTicketModal v-model:open="isNewModalOpen" :ticket="editingTicket" :customers="customers" @saved="handleTicketSaved" />

    <RepairsRepairDetailsModal
      v-model:open="isDetailsModalOpen"
      :ticket="selectedTicket"
      :products="products"
      @updated="handleTicketUpdated"
      @edit="handleEditTicket"
    />
  </div>
</template>
