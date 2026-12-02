<script setup lang="ts">
import type { CustomerInput, CustomerRecord } from '~/types/domain'
import { customerSchema } from '~/schemas/customer'
import { validateWithZodSchema } from '~/utils/zodFormValidation'
import { useCustomers } from '~/composables/useCustomers'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'

const props = defineProps<{
  open: boolean
  customer: CustomerRecord | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: []
}>()

const { t } = useI18n()
const { saveCustomer } = useCustomers()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  fullName: '',
  phoneNumber: '',
  secondaryPhone: '',
  notes: ''
})
const isSubmitting = ref(false)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      return
    }
    if (props.customer) {
      formState.fullName = props.customer.fullName
      formState.phoneNumber = props.customer.phoneNumber
      formState.secondaryPhone = props.customer.secondaryPhone ?? ''
      formState.notes = props.customer.notes ?? ''
    } else {
      formState.fullName = ''
      formState.phoneNumber = ''
      formState.secondaryPhone = ''
      formState.notes = ''
    }
  }
)

function buildCustomerPayload(): CustomerInput {
  return {
    id: props.customer?.id ?? null,
    fullName: formState.fullName,
    phoneNumber: formState.phoneNumber,
    secondaryPhone: formState.secondaryPhone.trim() || null,
    notes: formState.notes.trim() || null
  }
}

async function handleSubmit(): Promise<void> {
  const candidate = buildCustomerPayload()
  const parsed = customerSchema.safeParse(candidate)
  if (!parsed.success) {
    return
  }

  isSubmitting.value = true
  try {
    await saveCustomer({
      id: candidate.id,
      fullName: parsed.data.fullName,
      phoneNumber: parsed.data.phoneNumber,
      secondaryPhone: candidate.secondaryPhone,
      notes: candidate.notes
    })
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
  <UModal :open="props.open" class="max-w-xl" @update:open="emit('update:open', $event)">
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <h3 class="text-xl font-bold min-w-0">
            {{ props.customer ? $t('customers.editCustomer') : $t('customers.addCustomer') }}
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
          :validate="() => validateWithZodSchema(customerSchema, buildCustomerPayload(), t)"
          class="w-full min-w-0 flex flex-col gap-4"
          @submit="handleSubmit"
        >
          <UFormField name="fullName" :label="$t('customers.form.fullNameLabel')" required>
            <UInput
              v-model="formState.fullName"
              size="xl"
              :placeholder="$t('customers.form.fullNamePlaceholder')"
              class="w-full"
            />
          </UFormField>

          <UFormField name="phoneNumber" :label="$t('customers.form.phoneLabel')" required>
            <CommonMaskedPhoneInput
              v-model="formState.phoneNumber"
              :placeholder="$t('customers.form.phonePlaceholder')"
            />
          </UFormField>

          <UFormField name="secondaryPhone" :label="$t('customers.form.secondaryPhoneLabel')">
            <CommonMaskedPhoneInput v-model="formState.secondaryPhone" />
          </UFormField>

          <UFormField name="notes" :label="$t('customers.form.notesLabel')">
            <UTextarea v-model="formState.notes" :rows="3" class="w-full" />
          </UFormField>

          <div class="flex justify-end gap-3 pt-3 border-t border-[var(--dk-border)]">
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
