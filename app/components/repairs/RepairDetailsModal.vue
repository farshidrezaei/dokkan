<script setup lang="ts">
import {
  ConfirmationTier,
  RepairStatus,
  type ProductRecord,
  type RepairPartInput,
  type RepairSettlementInput,
  type RepairTicketRecord
} from '~/types/domain'
import { useRepairs } from '~/composables/useRepairs'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  open: boolean
  ticket: RepairTicketRecord | null
  products: ProductRecord[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  updated: [ticket: RepairTicketRecord]
  edit: [ticket: RepairTicketRecord]
}>()

const { updateTicketStatus, completeDelivery, attachPart, removePart } = useRepairs()
const { printRepairSlip } = usePrintableDocument()
const { notifySuccess, notifyUndoable, notifyError } = useApplicationNotifications()

const isSettlementPanelOpen = ref(false)
const isUpdating = ref(false)
const isCancelConfirmOpen = ref(false)

const statusActions: Array<{ status: RepairStatus; labelKey: string }> = [
  { status: RepairStatus.Received, labelKey: 'repairs.statuses.received' },
  { status: RepairStatus.Diagnosing, labelKey: 'repairs.statuses.diagnosing' },
  { status: RepairStatus.InRepair, labelKey: 'repairs.statuses.inRepair' },
  { status: RepairStatus.ReadyForPickup, labelKey: 'repairs.statuses.readyForPickup' },
  { status: RepairStatus.Delivered, labelKey: 'repairs.statuses.delivered' }
]

const isTicketClosed = computed(() =>
  props.ticket
    ? props.ticket.status === RepairStatus.Delivered ||
      props.ticket.status === RepairStatus.Cancelled
    : false
)

const finalPayableAmount = computed(() => {
  if (!props.ticket) {
    return 0
  }
  const total = props.ticket.laborFee + props.ticket.partsTotal
  return Math.max(0, total - props.ticket.depositPaid - props.ticket.settlementPaidAmount)
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      isSettlementPanelOpen.value = false
    }
  }
)

async function handleStatusChange(nextStatus: RepairStatus): Promise<void> {
  if (!props.ticket || props.ticket.status === nextStatus || isTicketClosed.value) {
    return
  }
  if (nextStatus === RepairStatus.Delivered) {
    isSettlementPanelOpen.value = true
    return
  }
  const previousStatus = props.ticket.status
  const ticketId = props.ticket.id
  isUpdating.value = true
  try {
    const updated = await updateTicketStatus(ticketId, nextStatus)
    emit('updated', updated)
    if (nextStatus === RepairStatus.Cancelled) {
      notifySuccess('common.notifications.saved')
    } else {
      notifyUndoable('common.notifications.saved', async () => {
        const reverted = await updateTicketStatus(ticketId, previousStatus)
        emit('updated', reverted)
      })
    }
  } catch (error) {
    notifyError(error)
  } finally {
    isUpdating.value = false
  }
}

async function handleCompleteDelivery(payload: RepairSettlementInput): Promise<void> {
  isUpdating.value = true
  try {
    const updated = await completeDelivery(payload)
    isSettlementPanelOpen.value = false
    emit('updated', updated)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isUpdating.value = false
  }
}

async function handleAttachPart(payload: RepairPartInput): Promise<void> {
  isUpdating.value = true
  try {
    const updated = await attachPart(payload)
    emit('updated', updated)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isUpdating.value = false
  }
}

async function handleRemovePart(partId: string): Promise<void> {
  isUpdating.value = true
  try {
    const updated = await removePart(partId)
    emit('updated', updated)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isUpdating.value = false
  }
}
</script>

<template>
  <UModal :open="props.open" class="max-w-3xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        v-if="props.ticket"
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <div class="min-w-0">
            <h3 class="text-xl font-bold dk-tabular-numbers">
              {{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(props.ticket.ticketNumber) }}
            </h3>
            <p class="text-sm text-[var(--dk-muted)]">
              {{ props.ticket.deviceName }} — {{ props.ticket.customerName }}
            </p>
          </div>
          <div class="flex flex-wrap items-center gap-2 shrink-0">
            <UButton
              v-if="!isTicketClosed"
              variant="outline"
              color="neutral"
              size="lg"
              icon="i-lucide-pencil"
              @click="emit('edit', props.ticket)"
            >
              {{ $t('repairs.details.editTicketButton') }}
            </UButton>
            <UButton
              variant="outline"
              color="neutral"
              size="lg"
              icon="i-lucide-printer"
              @click="printRepairSlip(props.ticket)"
            >
              {{ $t('repairs.details.printSlipButton') }}
            </UButton>
            <UButton
              variant="ghost"
              color="neutral"
              icon="i-lucide-x"
              :aria-label="$t('common.actions.close')"
              @click="emit('update:open', false)"
            />
          </div>
        </div>

        <UAlert
          v-if="isTicketClosed"
          color="neutral"
          variant="subtle"
          icon="i-lucide-lock"
          :title="$t('repairs.details.closedNotice')"
        />

        <div class="flex flex-wrap gap-2">
          <UButton
            v-for="item in statusActions"
            :key="item.status"
            size="md"
            :variant="props.ticket.status === item.status ? 'solid' : 'outline'"
            :color="props.ticket.status === item.status ? 'primary' : 'neutral'"
            :disabled="isUpdating || isTicketClosed"
            @click="handleStatusChange(item.status)"
          >
            {{ $t(item.labelKey) }}
          </UButton>
          <UButton
            size="md"
            :variant="props.ticket.status === RepairStatus.Cancelled ? 'solid' : 'outline'"
            color="error"
            :disabled="isUpdating || isTicketClosed"
            @click="isCancelConfirmOpen = true"
          >
            {{ $t('repairs.statuses.cancelled') }}
          </UButton>
        </div>

        <RepairsRepairSettlementPanel
          v-if="isSettlementPanelOpen && !isTicketClosed"
          :ticket="props.ticket"
          :is-updating="isUpdating"
          @close="isSettlementPanelOpen = false"
          @submit="handleCompleteDelivery"
        />

        <RepairsRepairCustomerNotifyCard :ticket="props.ticket" :final-payable-amount="finalPayableAmount" />

        <RepairsRepairPartsSection
          :ticket-id="props.ticket.id"
          :parts="props.ticket.parts"
          :products="props.products"
          :is-closed="isTicketClosed"
          :is-updating="isUpdating"
          @attach="handleAttachPart"
          @remove="handleRemovePart"
        />

        <RepairsRepairSummaryCards :ticket="props.ticket" :final-payable-amount="finalPayableAmount" />
      </div>
    </template>
  </UModal>

  <CommonConfirmDialog
    v-model:open="isCancelConfirmOpen"
    :tier="ConfirmationTier.Standard"
    title-key="repairs.details.cancelConfirmTitle"
    description-key="repairs.details.cancelConfirmDescription"
    confirm-label-key="common.actions.confirm"
    @confirm="isCancelConfirmOpen = false; handleStatusChange(RepairStatus.Cancelled)"
  />
</template>
