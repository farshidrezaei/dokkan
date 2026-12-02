<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { RepairStatus, type RepairTicketRecord } from '~/types/domain'
import { useRepairs } from '~/composables/useRepairs'
import { useCustomers } from '~/composables/useCustomers'
import { useInventory } from '~/composables/useInventory'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { formatPersianDigits } from '~/utils/persianNumbers'

const { t } = useI18n()
const { tickets, isLoading, refreshTickets } = useRepairs()
const { customers, refreshCustomers } = useCustomers()
const { products, refreshInventory } = useInventory()
const { notifySuccess } = useApplicationNotifications()

const searchQuery = ref('')
const selectedStatusFilter = ref<string>('all')
const isNewModalOpen = ref(false)
const editingTicket = ref<RepairTicketRecord | null>(null)
const selectedTicket = ref<RepairTicketRecord | null>(null)
const isDetailsModalOpen = ref(false)

onMounted(() => {
  void Promise.all([refreshTickets(), refreshCustomers(), refreshInventory()])
})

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

const statusTabItems = computed<TabsItem[]>(() => [
  { label: t('common.labels.all'), value: 'all' },
  ...Object.entries(statusLabelMap).map(([statusValue, labelKey]) => ({
    label: t(labelKey),
    value: statusValue
  }))
])

const filteredTickets = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  return tickets.value.filter((ticket) => {
    if (selectedStatusFilter.value !== 'all' && ticket.status !== selectedStatusFilter.value) {
      return false
    }
    if (!query) {
      return true
    }
    return (
      ticket.deviceName.toLowerCase().includes(query) ||
      ticket.customerName.toLowerCase().includes(query) ||
      ticket.customerPhone.toLowerCase().includes(query) ||
      String(ticket.ticketNumber).includes(query)
    )
  })
})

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
  await refreshTickets()
  if (selectedTicket.value) {
    const refreshedMatch = tickets.value.find((item) => item.id === selectedTicket.value?.id)
    if (refreshedMatch) {
      selectedTicket.value = refreshedMatch
    }
  }
}

function handleTicketUpdated(updated: RepairTicketRecord): void {
  selectedTicket.value = updated
  void refreshTickets()
}

async function copyPhone(phone: string): Promise<void> {
  if (!import.meta.client) {
    return
  }
  await navigator.clipboard.writeText(phone)
  notifySuccess('common.notifications.copied')
}
</script>

<template>
  <div class="flex flex-col gap-6 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="repairs.title">
      <template #actions>
        <UButton color="primary" size="lg" icon="i-lucide-plus" @click="openNewTicketModal">
          {{ $t('repairs.newTicketButton') }}
        </UButton>
      </template>
    </CommonModulePageHeader>

    <UInput
      v-model="searchQuery"
      size="xl"
      icon="i-lucide-search"
      :placeholder="$t('repairs.searchPlaceholder')"
      class="w-full"
    />

    <UTabs
      v-model="selectedStatusFilter"
      :items="statusTabItems"
      :content="false"
      variant="pill"
      size="lg"
      class="overflow-x-auto"
    />

    <div v-if="isLoading" class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <USkeleton v-for="slot in 4" :key="slot" class="h-36 w-full rounded-xl" />
    </div>

    <UEmpty
      v-else-if="filteredTickets.length === 0"
      icon="i-lucide-wrench"
      :title="$t('repairs.emptyTitle')"
      :description="$t('repairs.emptyDescription')"
      :actions="[{ icon: 'i-lucide-plus', label: $t('repairs.newTicketButton'), onClick: () => { isNewModalOpen = true } }]"
    />

    <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <UCard v-for="ticket in filteredTickets" :key="ticket.id">
        <div class="flex flex-col justify-between gap-4 h-full">
          <div class="flex items-start justify-between gap-3">
            <div>
              <div class="text-xs text-[var(--dk-muted)] dk-tabular-numbers">
                {{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(ticket.ticketNumber) }}
              </div>
              <h3 class="text-lg font-bold">{{ ticket.deviceName }}</h3>
              <p class="text-sm text-[var(--dk-muted)]">{{ ticket.reportedIssue }}</p>
            </div>

            <UBadge :color="statusBadgeColorMap[ticket.status]" variant="subtle" size="md">
              {{ $t(statusLabelMap[ticket.status]) }}
            </UBadge>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--dk-border)] pt-3">
            <div class="text-sm">
              <span class="font-medium">{{ ticket.customerName }}</span>
              <span class="text-[var(--dk-muted)] ps-2 dk-tabular-numbers">
                {{ formatPersianDigits(ticket.customerPhone) }}
              </span>
            </div>

            <div class="flex items-center gap-2">
              <UButton
                variant="outline"
                color="neutral"
                size="md"
                icon="i-lucide-phone-call"
                @click="copyPhone(ticket.customerPhone)"
              >
                {{ $t('common.actions.copy') }}
              </UButton>
              <UButton color="primary" size="md" @click="openTicketDetails(ticket)">
                {{ $t('common.actions.details') }}
              </UButton>
            </div>
          </div>
        </div>
      </UCard>
    </div>

    <RepairsRepairTicketModal
      v-model:open="isNewModalOpen"
      :ticket="editingTicket"
      :customers="customers"
      @saved="handleTicketSaved"
    />

    <RepairsRepairDetailsModal
      v-model:open="isDetailsModalOpen"
      :ticket="selectedTicket"
      :products="products"
      @updated="handleTicketUpdated"
      @edit="handleEditTicket"
    />
  </div>
</template>
