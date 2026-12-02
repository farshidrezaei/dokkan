<script setup lang="ts">
import type { RepairTicketRecord } from '~/types/domain'
import { formatPersianCurrency } from '~/utils/persianNumbers'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const props = defineProps<{
  ticket: RepairTicketRecord
  finalPayableAmount: number
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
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
        {{ formatPersianCurrency(props.finalPayableAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
      </div>
    </UCard>
  </div>
</template>
