<script setup lang="ts">
import type { CustomerRecord, RepairTicketInput, RepairTicketRecord } from '~/types/domain'
import { repairTicketSchema } from '~/schemas/repairs'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useRepairs } from '~/composables/useRepairs'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { buildCustomerSearchOptions } from '~/utils/customerOptions'

const props = defineProps<{
  open: boolean
  ticket: RepairTicketRecord | null
  customers: CustomerRecord[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: []
}>()

const { t } = useI18n()
const { saveTicket } = useRepairs()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  customerId: '',
  deviceName: '',
  deviceSerial: '',
  reportedIssue: '',
  technicianNotes: '',
  estimatedCost: 0,
  laborFee: 0,
  depositPaid: 0
})
const isSubmitting = ref(false)

const customerOptions = computed(() => buildCustomerSearchOptions(props.customers))

function buildTicketPayload(): RepairTicketInput {
  return {
    id: props.ticket?.id ?? null,
    customerId: formState.customerId,
    deviceName: formState.deviceName,
    deviceSerial: formState.deviceSerial.trim() || null,
    reportedIssue: formState.reportedIssue,
    technicianNotes: formState.technicianNotes.trim() || null,
    estimatedCost: formState.estimatedCost,
    laborFee: formState.laborFee,
    depositPaid: formState.depositPaid
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      return
    }
    if (props.ticket) {
      formState.customerId = props.ticket.customerId
      formState.deviceName = props.ticket.deviceName
      formState.deviceSerial = props.ticket.deviceSerial ?? ''
      formState.reportedIssue = props.ticket.reportedIssue
      formState.technicianNotes = props.ticket.technicianNotes ?? ''
      formState.estimatedCost = props.ticket.estimatedCost
      formState.laborFee = props.ticket.laborFee
      formState.depositPaid = props.ticket.depositPaid
    } else {
      formState.customerId = props.customers[0]?.id ?? ''
      formState.deviceName = ''
      formState.deviceSerial = ''
      formState.reportedIssue = ''
      formState.technicianNotes = ''
      formState.estimatedCost = 0
      formState.laborFee = 0
      formState.depositPaid = 0
    }
  }
)

async function handleSubmit(): Promise<void> {
  const candidate = buildTicketPayload()
  const parsed = repairTicketSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

  isSubmitting.value = true
  try {
    await saveTicket(candidate)
    notifySuccess('common.notifications.saved')
    emit('saved')
    emit('update:open', false)
  } catch (error) {
    notifyError(error)
  } finally {
    isSubmitting.value = false
  }
}
</script>

<template>
  <UModal
    :open="props.open"
    class="max-w-2xl"
    :ui="{ overlay: 'z-[60]', content: 'z-[60]' }"
    @update:open="emit('update:open', $event)"
  >
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <h3 class="text-xl font-bold min-w-0">
            {{ props.ticket ? $t('repairs.details.editTicketButton') : $t('repairs.newTicketButton') }}
          </h3>
          <UButton
            variant="ghost"
            color="neutral"
            icon="i-lucide-x"
            class="shrink-0"
            :aria-label="$t('common.actions.close')"
            @click="emit('update:open', false)"
          />
        </div>

        <UForm
          :state="formState"
          :validate="() => validateWithZodSchema(repairTicketSchema, buildTicketPayload(), t)"
          class="grid grid-cols-1 md:grid-cols-2 gap-4 w-full min-w-0"
          @submit="handleSubmit"
        >
          <UFormField name="customerId" :label="$t('repairs.form.customerLabel')" class="md:col-span-2 min-w-0" required>
            <USelectMenu
              v-model="formState.customerId"
              :items="customerOptions"
              value-key="value"
              :filter-fields="['label', 'searchPhone']"
              :search-input="{ placeholder: $t('customers.searchPlaceholder') }"
              :placeholder="$t('repairs.form.customerPlaceholder')"
              size="xl"
              class="w-full"
            >
              <template #empty>
                {{ $t('common.empty.noResults') }}
              </template>
            </USelectMenu>
          </UFormField>

          <UFormField name="deviceName" :label="$t('repairs.form.deviceNameLabel')" class="min-w-0" required>
            <UInput
              v-model="formState.deviceName"
              size="xl"
              :placeholder="$t('repairs.form.deviceNamePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="deviceSerial" :label="$t('repairs.form.deviceSerialLabel')" class="min-w-0">
            <UInput v-model="formState.deviceSerial" size="xl" dir="ltr" class="w-full dk-tabular-numbers" />
          </UFormField>

          <UFormField name="reportedIssue" :label="$t('repairs.form.reportedIssueLabel')" class="md:col-span-2 min-w-0" required>
            <UTextarea
              v-model="formState.reportedIssue"
              :rows="3"
              :placeholder="$t('repairs.form.reportedIssuePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <CommonCurrencyInput
            v-model="formState.estimatedCost"
            name="estimatedCost"
            :label="$t('repairs.form.estimatedCostLabel')"
          />

          <CommonCurrencyInput
            v-model="formState.depositPaid"
            name="depositPaid"
            :label="$t('repairs.form.depositPaidLabel')"
          />

          <CommonCurrencyInput
            v-model="formState.laborFee"
            name="laborFee"
            :label="$t('repairs.form.laborFeeLabel')"
            class="md:col-span-2"
          />

          <UFormField name="technicianNotes" :label="$t('repairs.form.technicianNotesLabel')" class="md:col-span-2">
            <UTextarea v-model="formState.technicianNotes" :rows="2" class="w-full" />
          </UFormField>

          <div class="md:col-span-2 flex justify-end gap-3 pt-3 border-t border-[var(--dk-border)]">
            <UButton type="button" variant="outline" color="neutral" size="lg" @click="emit('update:open', false)">
              {{ $t('common.actions.cancel') }}
            </UButton>
            <UButton type="submit" color="primary" size="lg" :loading="isSubmitting">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
