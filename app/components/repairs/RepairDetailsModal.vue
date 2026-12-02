<script setup lang="ts">
import {
  ConfirmationTier,
  PaymentMethod,
  RepairStatus,
  type ProductRecord,
  type RepairTicketRecord
} from '~/types/domain'
import { repairPartSchema, repairSettlementSchema } from '~/schemas/repairs'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useRepairs } from '~/composables/useRepairs'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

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

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { updateTicketStatus, completeDelivery, attachPart, removePart } = useRepairs()
const { printRepairSlip } = usePrintableDocument()
const { notifySuccess, notifyUndoable, notifyError } = useApplicationNotifications()

const partFormState = reactive({
  productId: '',
  quantity: 1
})
const isSettlementPanelOpen = ref(false)
const settlementFormState = reactive<{
  laborFee: number
  settlementPaidAmount: number
  paymentMethod: PaymentMethod
  technicianNotes: string
}>({
  laborFee: 0,
  settlementPaidAmount: 0,
  paymentMethod: PaymentMethod.Cash,
  technicianNotes: ''
})
const isUpdating = ref(false)
const isCancelConfirmOpen = ref(false)

const statusActions: Array<{ status: RepairStatus; labelKey: string }> = [
  { status: RepairStatus.Received, labelKey: 'repairs.statuses.received' },
  { status: RepairStatus.Diagnosing, labelKey: 'repairs.statuses.diagnosing' },
  { status: RepairStatus.InRepair, labelKey: 'repairs.statuses.inRepair' },
  { status: RepairStatus.ReadyForPickup, labelKey: 'repairs.statuses.readyForPickup' },
  { status: RepairStatus.Delivered, labelKey: 'repairs.statuses.delivered' }
]

const paymentMethodOptions = computed(() => [
  { label: t('sales.paymentMethods.cash'), value: PaymentMethod.Cash },
  { label: t('sales.paymentMethods.cardTransfer'), value: PaymentMethod.CardTransfer },
  { label: t('sales.paymentMethods.creditLedger'), value: PaymentMethod.CreditLedger }
])

const isTicketClosed = computed(() =>
  props.ticket
    ? props.ticket.status === RepairStatus.Delivered ||
      props.ticket.status === RepairStatus.Cancelled
    : false
)

const productOptions = computed(() =>
  props.products.map((product) => ({
    label: `${product.name} (${formatPersianCurrency(product.sellingPrice)})`,
    value: product.id
  }))
)

const finalPayableAmount = computed(() => {
  if (!props.ticket) {
    return 0
  }
  const total = props.ticket.laborFee + props.ticket.partsTotal
  return Math.max(0, total - props.ticket.depositPaid - props.ticket.settlementPaidAmount)
})

const settlementExpectedRemaining = computed(() => {
  if (!props.ticket) {
    return 0
  }
  const total = settlementFormState.laborFee + props.ticket.partsTotal
  return Math.max(0, total - props.ticket.depositPaid)
})

const settlementUnpaidDebt = computed(() => {
  const paid =
    settlementFormState.paymentMethod === PaymentMethod.CreditLedger
      ? 0
      : Math.min(settlementFormState.settlementPaidAmount, settlementExpectedRemaining.value)
  return Math.max(0, settlementExpectedRemaining.value - paid)
})

function buildPartPayload() {
  return {
    repairTicketId: props.ticket?.id ?? '',
    productId: partFormState.productId,
    quantity: Number(partFormState.quantity)
  }
}

function buildSettlementPayload() {
  return {
    ticketId: props.ticket?.id ?? '',
    laborFee: settlementFormState.laborFee,
    settlementPaidAmount:
      settlementFormState.paymentMethod === PaymentMethod.CreditLedger
        ? 0
        : settlementFormState.settlementPaidAmount,
    paymentMethod: settlementFormState.paymentMethod,
    technicianNotes: settlementFormState.technicianNotes.trim() || null
  }
}

function openSettlementPanel(): void {
  if (!props.ticket || isTicketClosed.value) {
    return
  }
  settlementFormState.laborFee = props.ticket.laborFee
  settlementFormState.paymentMethod = PaymentMethod.Cash
  settlementFormState.settlementPaidAmount = Math.max(
    0,
    props.ticket.laborFee + props.ticket.partsTotal - props.ticket.depositPaid
  )
  settlementFormState.technicianNotes = props.ticket.technicianNotes ?? ''
  isSettlementPanelOpen.value = true
}

watch(
  () => settlementFormState.paymentMethod,
  (method) => {
    if (method === PaymentMethod.CreditLedger) {
      settlementFormState.settlementPaidAmount = 0
    } else {
      settlementFormState.settlementPaidAmount = settlementExpectedRemaining.value
    }
  }
)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      partFormState.productId = props.products[0]?.id ?? ''
      partFormState.quantity = 1
      isSettlementPanelOpen.value = false
    }
  }
)

async function handleStatusChange(nextStatus: RepairStatus): Promise<void> {
  if (!props.ticket || props.ticket.status === nextStatus || isTicketClosed.value) {
    return
  }
  if (nextStatus === RepairStatus.Delivered) {
    openSettlementPanel()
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

async function handleCompleteDelivery(): Promise<void> {
  const candidate = buildSettlementPayload()
  const parsed = repairSettlementSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

  isUpdating.value = true
  try {
    const updated = await completeDelivery(parsed.data)
    isSettlementPanelOpen.value = false
    emit('updated', updated)
    notifySuccess('common.notifications.saved')
  } catch (error) {
    notifyError(error)
  } finally {
    isUpdating.value = false
  }
}

async function handleConfirmedCancel(): Promise<void> {
  isCancelConfirmOpen.value = false
  await handleStatusChange(RepairStatus.Cancelled)
}

async function handleAttachPart(): Promise<void> {
  if (!props.ticket) {
    return
  }
  const candidate = buildPartPayload()
  const parsed = repairPartSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

  isUpdating.value = true
  try {
    const updated = await attachPart(candidate)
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

async function copyCustomerPhone(): Promise<void> {
  if (!props.ticket || !import.meta.client) {
    return
  }
  await navigator.clipboard.writeText(props.ticket.customerPhone)
  notifySuccess('common.notifications.copied')
}

async function copyReadyNotificationMessage(): Promise<void> {
  if (!props.ticket || !import.meta.client) {
    return
  }
  const totalAmount = `${formatPersianCurrency(finalPayableAmount.value)} ${t(configurationStore.currencyLabelKey)}`
  const message = t('repairs.details.readyMessageTemplate', {
    customerName: props.ticket.customerName,
    deviceName: props.ticket.deviceName,
    ticketNumber: formatPersianDigits(props.ticket.ticketNumber),
    shopName: configurationStore.configuration.shopName || t('application.name'),
    totalAmount
  })
  await navigator.clipboard.writeText(message)
  notifySuccess('common.notifications.copied')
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

        <UCard v-if="isSettlementPanelOpen && !isTicketClosed" class="border border-[var(--dk-primary)]">
          <UForm
            :state="settlementFormState"
            :validate="() => validateWithZodSchema(repairSettlementSchema, buildSettlementPayload(), t)"
            class="flex flex-col gap-4"
            @submit="handleCompleteDelivery"
          >
            <div class="flex items-center justify-between gap-2">
              <h4 class="text-base font-bold">{{ $t('repairs.details.settlementTitle') }}</h4>
              <UButton
                type="button"
                variant="ghost"
                color="neutral"
                size="sm"
                icon="i-lucide-x"
                :aria-label="$t('common.actions.close')"
                @click="isSettlementPanelOpen = false"
              />
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <CommonCurrencyInput
                v-model="settlementFormState.laborFee"
                name="laborFee"
                :label="$t('repairs.form.laborFeeLabel')"
              />
              <UFormField name="paymentMethod" :label="$t('sales.paymentMethodLabel')">
                <USelect
                  v-model="settlementFormState.paymentMethod"
                  :items="paymentMethodOptions"
                  size="xl"
                  class="w-full"
                />
              </UFormField>
            </div>

            <CommonCurrencyInput
              v-model="settlementFormState.settlementPaidAmount"
              name="settlementPaidAmount"
              :label="$t('repairs.details.settlementPaidLabel')"
              :disabled="settlementFormState.paymentMethod === PaymentMethod.CreditLedger"
            />

            <UFormField name="technicianNotes" :label="$t('repairs.form.technicianNotesLabel')">
              <UInput v-model="settlementFormState.technicianNotes" size="xl" class="w-full" />
            </UFormField>

            <div
              v-if="settlementUnpaidDebt > 0"
              class="flex justify-between text-sm font-semibold text-[var(--dk-danger)] dk-tabular-numbers"
            >
              <span>{{ $t('repairs.details.remainingDebtAfterSettlementLabel') }}</span>
              <span>
                {{ formatPersianCurrency(settlementUnpaidDebt) }} {{ $t(configurationStore.currencyLabelKey) }}
              </span>
            </div>

            <div class="flex justify-end gap-2">
              <UButton type="button" color="neutral" variant="outline" size="lg" @click="isSettlementPanelOpen = false">
                {{ $t('common.actions.cancel') }}
              </UButton>
              <UButton type="submit" color="primary" size="lg" :loading="isUpdating">
                {{ $t('repairs.details.saveSettlementButton') }}
              </UButton>
            </div>
          </UForm>
        </UCard>

        <UCard>
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <div class="text-sm font-semibold">{{ $t('repairs.details.notifyCustomerTitle') }}</div>
              <div class="text-base dk-tabular-numbers">{{ formatPersianDigits(props.ticket.customerPhone) }}</div>
            </div>
            <div class="flex flex-wrap gap-2">
              <UButton variant="outline" color="neutral" size="lg" icon="i-lucide-phone-call" @click="copyCustomerPhone">
                {{ $t('repairs.details.copyPhoneButton') }}
              </UButton>
              <UButton color="primary" size="lg" icon="i-lucide-copy" @click="copyReadyNotificationMessage">
                {{ $t('repairs.details.copySmsButton') }}
              </UButton>
            </div>
          </div>
        </UCard>

        <div class="flex flex-col gap-3 border-t border-[var(--dk-border)] pt-4 min-w-0">
          <h4 class="text-base font-bold">{{ $t('repairs.details.partsTitle') }}</h4>

          <UForm
            v-if="!isTicketClosed"
            :state="partFormState"
            :validate="() => validateWithZodSchema(repairPartSchema, buildPartPayload(), t)"
            class="grid grid-cols-1 sm:grid-cols-12 gap-2 items-start w-full min-w-0"
            @submit="handleAttachPart"
          >
            <UFormField name="productId" :label="$t('repairs.details.addPartLabel')" class="sm:col-span-6 min-w-0">
              <USelect v-model="partFormState.productId" :items="productOptions" size="lg" class="w-full" />
            </UFormField>
            <UFormField name="quantity" :label="$t('common.labels.count')" class="sm:col-span-3 min-w-0">
              <UInputNumber v-model="partFormState.quantity" :min="1" :step="1" :step-snapping="false" size="lg" class="w-full dk-tabular-numbers" />
            </UFormField>
            <div class="sm:col-span-3 sm:pt-6 min-w-0">
              <UButton type="submit" color="primary" size="lg" block :loading="isUpdating">
                {{ $t('common.actions.add') }}
              </UButton>
            </div>
          </UForm>

          <div v-if="props.ticket.parts.length > 0" class="flex flex-col gap-1.5 min-w-0">
            <div
              v-for="part in props.ticket.parts"
              :key="part.id"
              class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
            >
              <span>{{ part.productNameSnapshot }} × {{ formatPersianDigits(part.quantity) }}</span>
              <div class="flex items-center gap-3">
                <span>{{ formatPersianCurrency(part.unitSellingPrice * part.quantity) }}</span>
                <UButton
                  v-if="!isTicketClosed"
                  variant="ghost"
                  color="error"
                  size="sm"
                  icon="i-lucide-trash-2"
                  :aria-label="$t('repairs.details.removePartLabel')"
                  :title="$t('repairs.details.removePartLabel')"
                  :disabled="isUpdating"
                  @click="handleRemovePart(part.id)"
                />
              </div>
            </div>
          </div>
        </div>

        <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 border-t border-[var(--dk-border)] pt-4 dk-tabular-numbers">
          <UCard>
            <div class="text-xs text-[var(--dk-muted)]">{{ $t('repairs.form.laborFeeLabel') }}</div>
            <div class="font-bold">{{ formatPersianCurrency(props.ticket.laborFee) }}</div>
          </UCard>
          <UCard>
            <div class="text-xs text-[var(--dk-muted)]">{{ $t('repairs.details.partsTotalLabel') }}</div>
            <div class="font-bold">{{ formatPersianCurrency(props.ticket.partsTotal) }}</div>
          </UCard>
          <UCard>
            <div class="text-xs text-[var(--dk-muted)]">{{ $t('repairs.form.depositPaidLabel') }}</div>
            <div class="font-bold">{{ formatPersianCurrency(props.ticket.depositPaid) }}</div>
          </UCard>
          <UCard v-if="props.ticket.settlementPaidAmount > 0">
            <div class="text-xs text-[var(--dk-muted)]">{{ $t('repairs.details.settledPaidSoFarLabel') }}</div>
            <div class="font-bold">{{ formatPersianCurrency(props.ticket.settlementPaidAmount) }}</div>
          </UCard>
          <UCard>
            <div class="text-xs text-[var(--dk-muted)]">{{ $t('repairs.details.finalPayableLabel') }}</div>
            <div class="font-bold text-[var(--dk-primary)]">
              {{ formatPersianCurrency(finalPayableAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
            </div>
          </UCard>
        </div>
      </div>
    </template>
  </UModal>

  <CommonConfirmDialog
    v-model:open="isCancelConfirmOpen"
    :tier="ConfirmationTier.Standard"
    title-key="repairs.details.cancelConfirmTitle"
    description-key="repairs.details.cancelConfirmDescription"
    confirm-label-key="common.actions.confirm"
    @confirm="handleConfirmedCancel"
  />
</template>
