<script setup lang="ts">
import type { CustomerHistory } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatIsoToJalaliDate, resolveLedgerKindTranslationKey } from '~/utils/customerLedgerLabels'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

defineProps<{
  history: CustomerHistory
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
  <div class="flex flex-col gap-2 mb-3">
    <div class="font-bold text-center">{{ $t('print.customerStatementTitle') }}</div>
    <div class="flex justify-between">
      <span>{{ $t('print.customerLabel') }} {{ history.customer.fullName }}</span>
      <span class="dk-tabular-numbers">{{ formatPersianDigits(history.customer.phoneNumber) }}</span>
    </div>
    <div class="flex justify-between font-bold border-y border-neutral-300 py-1.5 dk-tabular-numbers">
      <span>{{ $t('print.statementBalanceLabel') }}</span>
      <span>
        {{ formatPersianCurrency(Math.abs(history.customer.balance)) }}
        {{ $t(configurationStore.currencyLabelKey) }}
        ({{
          history.customer.balance > 0
            ? $t('customers.ledger.debtorLabel')
            : history.customer.balance < 0
              ? $t('customers.ledger.creditorLabel')
              : $t('customers.ledger.settledLabel')
        }})
      </span>
    </div>
    <div class="font-semibold pt-1">{{ $t('print.statementTransactionsTitle') }}</div>
    <table class="w-full border-collapse dk-tabular-numbers">
      <tbody>
        <tr
          v-for="entry in history.ledgerEntries.slice(0, 15)"
          :key="entry.id"
          class="border-b border-neutral-200"
        >
          <td class="py-1">{{ $t(resolveLedgerKindTranslationKey(entry.entryKind)) }}</td>
          <td class="py-1 text-center">{{ formatIsoToJalaliDate(entry.createdAt) }}</td>
          <td class="py-1 text-end">{{ formatPersianCurrency(entry.amount) }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
