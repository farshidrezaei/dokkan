<script setup lang="ts">
import type { SaleRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatIsoToJalaliDate } from '~/utils/customerLedgerLabels'
import {
  formatAmountInPersianWords,
  formatPersianCurrency,
  formatPersianDigits
} from '~/utils/persianNumbers'

defineProps<{
  sale: SaleRecord
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
  <div class="flex flex-col gap-1 mb-3">
    <div class="font-bold text-center">{{ $t('print.invoiceTitle') }}</div>
    <div class="flex justify-between dk-tabular-numbers">
      <span>{{ $t('print.numberLabel') }} {{ formatPersianDigits(sale.invoiceNumber) }}</span>
      <span>{{ $t('print.dateLabel') }} {{ formatIsoToJalaliDate(sale.createdAt) }}</span>
    </div>
    <div v-if="sale.customerName">
      {{ $t('print.customerLabel') }} {{ sale.customerName }}
    </div>
  </div>

  <table class="w-full border-collapse mb-3 dk-tabular-numbers">
    <thead>
      <tr class="border-y border-neutral-300">
        <th class="py-1 text-start">{{ $t('print.itemHeader') }}</th>
        <th class="py-1 text-center">{{ $t('print.quantityHeader') }}</th>
        <th class="py-1 text-center">{{ $t('print.unitPriceHeader') }}</th>
        <th class="py-1 text-end">{{ $t('print.totalHeader') }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="item in sale.items" :key="item.id" class="border-b border-neutral-200">
        <td class="py-1">{{ item.productNameSnapshot }}</td>
        <td class="py-1 text-center">{{ formatPersianDigits(item.quantity) }}</td>
        <td class="py-1 text-center">{{ formatPersianCurrency(item.unitSellingPrice) }}</td>
        <td class="py-1 text-end">{{ formatPersianCurrency(item.lineTotal) }}</td>
      </tr>
    </tbody>
  </table>

  <div class="flex flex-col gap-1 border-t border-neutral-300 pt-2 dk-tabular-numbers">
    <div v-if="sale.discountAmount > 0" class="flex justify-between">
      <span>{{ $t('sales.discountLabel') }}</span>
      <span>{{ formatPersianCurrency(sale.discountAmount) }}</span>
    </div>
    <div class="flex justify-between font-bold">
      <span>{{ $t('sales.payableLabel') }}</span>
      <span>
        {{ formatPersianCurrency(sale.totalAmount) }}
        {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </div>
    <div class="flex justify-between">
      <span>{{ $t('print.paidAmountLabel') }}</span>
      <span>
        {{ formatPersianCurrency(sale.paidAmount) }}
        {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </div>
    <div v-if="sale.totalAmount - sale.paidAmount > 0" class="flex justify-between font-semibold">
      <span>{{ $t('print.remainingCreditLabel') }}</span>
      <span>
        {{ formatPersianCurrency(sale.totalAmount - sale.paidAmount) }}
        {{ $t(configurationStore.currencyLabelKey) }}
      </span>
    </div>
    <div class="text-xs text-neutral-700 pt-1">
      {{ formatAmountInPersianWords(sale.totalAmount) }}
      {{ $t(configurationStore.currencyLabelKey) }}
    </div>
  </div>
</template>
