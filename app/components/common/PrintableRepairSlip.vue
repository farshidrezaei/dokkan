<script setup lang="ts">
import type { RepairTicketRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatIsoToJalaliDate } from '~/utils/customerLedgerLabels'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  ticket: RepairTicketRecord
}>()

const configurationStore = useShopConfigurationStore()

const finalPayableAmount = computed(() =>
  Math.max(
    0,
    props.ticket.laborFee +
      props.ticket.partsTotal -
      props.ticket.depositPaid -
      props.ticket.settlementPaidAmount
  )
)
</script>

<template>
  <div class="flex flex-col gap-2 mb-3">
    <div class="font-bold text-center">{{ $t('print.repairSlipTitle') }}</div>
    <div class="flex justify-between dk-tabular-numbers">
      <span>{{ $t('print.numberLabel') }} {{ formatPersianDigits(ticket.ticketNumber) }}</span>
      <span>{{ $t('print.dateLabel') }} {{ formatIsoToJalaliDate(ticket.receivedAt) }}</span>
    </div>
    <div>
      {{ $t('print.customerLabel') }} {{ ticket.customerName }}
      ({{ formatPersianDigits(ticket.customerPhone) }})
    </div>
    <div>{{ $t('repairs.form.deviceNameLabel') }}: {{ ticket.deviceName }}</div>
    <div v-if="ticket.deviceSerial">
      {{ $t('print.serialLabel') }} {{ ticket.deviceSerial }}
    </div>
    <div>{{ $t('repairs.form.reportedIssueLabel') }}: {{ ticket.reportedIssue }}</div>

    <table v-if="ticket.parts.length > 0" class="w-full border-collapse my-2 dk-tabular-numbers">
      <thead>
        <tr class="border-y border-neutral-300">
          <th class="py-1 text-start">{{ $t('print.itemHeader') }}</th>
          <th class="py-1 text-center">{{ $t('print.quantityHeader') }}</th>
          <th class="py-1 text-end">{{ $t('print.totalHeader') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="part in ticket.parts" :key="part.id" class="border-b border-neutral-200">
          <td class="py-1">{{ part.productNameSnapshot }}</td>
          <td class="py-1 text-center">{{ formatPersianDigits(part.quantity) }}</td>
          <td class="py-1 text-end">{{ formatPersianCurrency(part.unitSellingPrice * part.quantity) }}</td>
        </tr>
      </tbody>
    </table>

    <div class="flex flex-col gap-1 border-t border-neutral-300 pt-2 dk-tabular-numbers">
      <div class="flex justify-between">
        <span>{{ $t('repairs.form.estimatedCostLabel') }}</span>
        <span>{{ formatPersianCurrency(ticket.estimatedCost) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
      <div class="flex justify-between">
        <span>{{ $t('repairs.form.laborFeeLabel') }}</span>
        <span>{{ formatPersianCurrency(ticket.laborFee) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
      <div class="flex justify-between">
        <span>{{ $t('repairs.details.partsTotalLabel') }}</span>
        <span>{{ formatPersianCurrency(ticket.partsTotal) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
      <div class="flex justify-between">
        <span>{{ $t('repairs.form.depositPaidLabel') }}</span>
        <span>{{ formatPersianCurrency(ticket.depositPaid) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
      <div v-if="ticket.settlementPaidAmount > 0" class="flex justify-between">
        <span>{{ $t('repairs.details.settledPaidSoFarLabel') }}</span>
        <span>{{ formatPersianCurrency(ticket.settlementPaidAmount) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
      <div class="flex justify-between font-bold border-t border-neutral-200 pt-1">
        <span>{{ $t('repairs.details.finalPayableLabel') }}</span>
        <span>{{ formatPersianCurrency(finalPayableAmount) }} {{ $t(configurationStore.currencyLabelKey) }}</span>
      </div>
    </div>

    <div class="border-t border-dashed border-neutral-400 pt-6 mt-2 text-center text-xs">
      {{ $t('print.customerSignatureLabel') }}
    </div>
  </div>
</template>
