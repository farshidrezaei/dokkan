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
  'select-existing': [customer: CustomerRecord]
}>()

const { t } = useI18n()
const { findCustomerByPhone, saveCustomer } = useCustomers()
const { notifySuccess, notifyError } = useApplicationNotifications()

const formState = reactive({
  fullName: '',
  phoneNumber: '',
  secondaryPhone: '',
  notes: ''
})
const isSubmitting = ref(false)
const duplicateCustomer = ref<CustomerRecord | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      duplicateCustomer.value = null
      return
    }
    duplicateCustomer.value = null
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

watch(
  () => formState.phoneNumber,
  async (nextPhone) => {
    const trimmed = nextPhone.trim()
    if (!props.open || trimmed.length < 10) {
      duplicateCustomer.value = null
      return
    }
    const existing = await findCustomerByPhone(trimmed)
    duplicateCustomer.value =
      existing && existing.id !== props.customer?.id ? existing : null
  }
)

function handleSelectExistingCustomer(): void {
  if (!duplicateCustomer.value) {
    return
  }
  emit('select-existing', duplicateCustomer.value)
  emit('update:open', false)
}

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
  if (duplicateCustomer.value) {
    return
  }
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

          <UAlert
            v-if="duplicateCustomer"
            color="warning"
            variant="subtle"
            icon="i-lucide-user-check"
            :title="$t('customers.form.duplicatePhoneTitle')"
            :description="
              $t('customers.form.duplicatePhoneDescription', {
                name: duplicateCustomer.fullName,
                phone: duplicateCustomer.phoneNumber
              })
            "
          >
            <template #actions>
              <UButton
                type="button"
                color="warning"
                variant="soft"
                size="sm"
                @click="handleSelectExistingCustomer"
              >
                {{ $t('customers.form.selectExistingCustomer') }}
              </UButton>
            </template>
          </UAlert>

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
            <UButton type="submit" color="primary" size="lg" :loading="isSubmitting" :disabled="Boolean(duplicateCustomer)">
              {{ $t('common.actions.save') }}
            </UButton>
          </div>
        </UForm>
      </div>
    </template>
  </UModal>
</template>
