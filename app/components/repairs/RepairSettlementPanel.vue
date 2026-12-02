<script setup lang="ts">
import { PaymentMethod, type RepairSettlementInput, type RepairTicketRecord } from '~/types/domain'
import { repairSettlementSchema } from '~/schemas/repairs'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const props = defineProps<{
  ticket: RepairTicketRecord
  isUpdating: boolean
}>()

const emit = defineEmits<{
  close: []
  submit: [payload: RepairSettlementInput]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const settlementFormState = reactive<{
  laborFee: number
  settlementPaidAmount: number
  paymentMethod: PaymentMethod
  technicianNotes: string
}>({
  laborFee: props.ticket.laborFee,
  settlementPaidAmount: Math.max(
    0,
    props.ticket.laborFee + props.ticket.partsTotal - props.ticket.depositPaid
  ),
  paymentMethod: PaymentMethod.Cash,
  technicianNotes: props.ticket.technicianNotes ?? ''
})

const paymentMethodOptions = computed(() => [
  { label: t('sales.paymentMethods.cash'), value: PaymentMethod.Cash },
  { label: t('sales.paymentMethods.cardTransfer'), value: PaymentMethod.CardTransfer },
  { label: t('sales.paymentMethods.creditLedger'), value: PaymentMethod.CreditLedger }
])

const settlementExpectedRemaining = computed(() => {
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

watch(
  () => settlementFormState.paymentMethod,
  (method) => {
    settlementFormState.settlementPaidAmount =
      method === PaymentMethod.CreditLedger ? 0 : settlementExpectedRemaining.value
  }
)

function buildSettlementPayload(): RepairSettlementInput {
  return {
    ticketId: props.ticket.id,
    laborFee: settlementFormState.laborFee,
    settlementPaidAmount:
      settlementFormState.paymentMethod === PaymentMethod.CreditLedger
        ? 0
        : settlementFormState.settlementPaidAmount,
    paymentMethod: settlementFormState.paymentMethod,
    technicianNotes: settlementFormState.technicianNotes.trim() || null
  }
}

function handleSubmit(): void {
  const parsed = repairSettlementSchema.safeParse(buildSettlementPayload())
  if (!parsed.success) {
    return
  }
  emit('submit', parsed.data)
}
</script>

<template>
  <UCard class="border border-[var(--dk-primary)]">
    <UForm
      :state="settlementFormState"
      :validate="() => validateWithZodSchema(repairSettlementSchema, buildSettlementPayload(), t)"
      class="flex flex-col gap-4"
      @submit="handleSubmit"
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
          @click="emit('close')"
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
        <UButton type="button" color="neutral" variant="outline" size="lg" @click="emit('close')">
          {{ $t('common.actions.cancel') }}
        </UButton>
        <UButton type="submit" color="primary" size="lg" :loading="props.isUpdating">
          {{ $t('repairs.details.saveSettlementButton') }}
        </UButton>
      </div>
    </UForm>
  </UCard>
</template>
