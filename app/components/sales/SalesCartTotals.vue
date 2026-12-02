<script setup lang="ts">
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency } from '~/utils/persianNumbers'

defineProps<{
  subtotalAmount: number
  totalPayableAmount: number
  remainingCreditAmount: number
  changeDueAmount: number
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
  <div class="flex flex-col gap-1.5 border-t border-[var(--dk-border)] pt-3 dk-tabular-numbers">
    <div class="flex justify-between text-sm text-[var(--dk-muted)]">
      <span>{{ $t('sales.subtotalLabel') }}</span>
      <span>{{ formatPersianCurrency(subtotalAmount) }}</span>
    </div>
    <div class="flex justify-between text-lg font-bold">
      <span>{{ $t('sales.payableLabel') }}</span>
      <span class="text-[var(--dk-primary)]">
        {{ formatPersianCurrency(totalPayableAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </div>
    <div v-if="remainingCreditAmount > 0" class="flex justify-between text-sm text-[var(--dk-danger)]">
      <span>{{ $t('sales.remainingCreditLabel') }}</span>
      <span>{{ formatPersianCurrency(remainingCreditAmount) }}</span>
    </div>
    <div v-if="changeDueAmount > 0" class="flex justify-between text-sm font-semibold text-[var(--dk-success)]">
      <span>{{ $t('sales.changeDueLabel') }}</span>
      <span>
        {{ formatPersianCurrency(changeDueAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </div>
  </div>
</template>
