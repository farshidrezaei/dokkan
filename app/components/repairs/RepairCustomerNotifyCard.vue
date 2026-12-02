<script setup lang="ts">
import type { RepairTicketRecord } from '~/types/domain'
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  ticket: RepairTicketRecord
  finalPayableAmount: number
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { notifySuccess } = useApplicationNotifications()

async function copyCustomerPhone(): Promise<void> {
  if (!import.meta.client) return
  await navigator.clipboard.writeText(props.ticket.customerPhone)
  notifySuccess('common.notifications.copied')
}

async function copyReadyNotificationMessage(): Promise<void> {
  if (!import.meta.client) return
  const totalAmount = `${formatPersianCurrency(props.finalPayableAmount)} ${t(configurationStore.currencyLabelKey)}`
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
</template>
