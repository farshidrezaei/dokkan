<script setup lang="ts">
import type { PrintablePayload } from '~/composables/usePrintableDocument'
import { PrintPaperProfile } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'
import {
  formatAmountInPersianWords,
  formatPersianCurrency,
  formatPersianDigits
} from '~/utils/persianNumbers'

const props = defineProps<{
  document: PrintablePayload
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const containerWidthClass = computed(() => {
  const profile = configurationStore.configuration.printPaperProfile
  if (profile === PrintPaperProfile.Thermal80mm) {
    return 'max-w-[78mm] text-xs'
  }
  if (profile === PrintPaperProfile.A5) {
    return 'max-w-[148mm] text-sm'
  }
  return 'max-w-[200mm] text-base'
})

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}

function ledgerKindLabel(kind: string): string {
  if (kind === 'payment') {
    return t('customers.ledger.paymentEntry')
  }
  if (kind === 'charge') {
    return t('customers.ledger.chargeEntry')
  }
  if (kind === 'repair_credit') {
    return t('customers.ledger.repairCreditEntry')
  }
  if (kind === 'sale_credit') {
    return t('customers.ledger.saleCreditEntry')
  }
  return t('customers.ledger.saleVoidReversalEntry')
}
</script>

<template>
  <div class="p-4 mx-auto text-neutral-950 bg-white w-full" :class="containerWidthClass">
    <div class="border-b border-neutral-300 pb-3 mb-3 text-center flex flex-col gap-1">
      <h1 class="text-lg font-bold">
        {{ configurationStore.configuration.shopName || $t('application.name') }}
      </h1>
      <p v-if="configurationStore.configuration.phoneNumber" class="dk-tabular-numbers">
        {{ $t('common.labels.phone') }}: {{ formatPersianDigits(configurationStore.configuration.phoneNumber) }}
      </p>
      <p v-if="configurationStore.configuration.address">
        {{ configurationStore.configuration.address }}
      </p>
    </div>

    <template v-if="props.document.kind === 'sale'">
      <div class="flex flex-col gap-1 mb-3">
        <div class="font-bold text-center">{{ $t('print.invoiceTitle') }}</div>
        <div class="flex justify-between dk-tabular-numbers">
          <span>{{ $t('print.numberLabel') }} {{ formatPersianDigits(props.document.sale.invoiceNumber) }}</span>
          <span>{{ $t('print.dateLabel') }} {{ formatDate(props.document.sale.createdAt) }}</span>
        </div>
        <div v-if="props.document.sale.customerName">
          {{ $t('print.customerLabel') }} {{ props.document.sale.customerName }}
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
          <tr v-for="item in props.document.sale.items" :key="item.id" class="border-b border-neutral-200">
            <td class="py-1">{{ item.productNameSnapshot }}</td>
            <td class="py-1 text-center">{{ formatPersianDigits(item.quantity) }}</td>
            <td class="py-1 text-center">{{ formatPersianCurrency(item.unitSellingPrice) }}</td>
            <td class="py-1 text-end">{{ formatPersianCurrency(item.lineTotal) }}</td>
          </tr>
        </tbody>
      </table>

      <div class="flex flex-col gap-1 border-t border-neutral-300 pt-2 dk-tabular-numbers">
        <div v-if="props.document.sale.discountAmount > 0" class="flex justify-between">
          <span>{{ $t('sales.discountLabel') }}</span>
          <span>{{ formatPersianCurrency(props.document.sale.discountAmount) }}</span>
        </div>
        <div class="flex justify-between font-bold">
          <span>{{ $t('sales.payableLabel') }}</span>
          <span>
            {{ formatPersianCurrency(props.document.sale.totalAmount) }}
            {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
        <div class="flex justify-between">
          <span>{{ $t('print.paidAmountLabel') }}</span>
          <span>
            {{ formatPersianCurrency(props.document.sale.paidAmount) }}
            {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
        <div
          v-if="props.document.sale.totalAmount - props.document.sale.paidAmount > 0"
          class="flex justify-between font-semibold"
        >
          <span>{{ $t('print.remainingCreditLabel') }}</span>
          <span>
            {{ formatPersianCurrency(props.document.sale.totalAmount - props.document.sale.paidAmount) }}
            {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
        <div class="text-xs text-neutral-700 pt-1">
          {{ formatAmountInPersianWords(props.document.sale.totalAmount) }}
          {{ $t(configurationStore.currencyLabelKey) }}
        </div>
      </div>
    </template>

    <template v-else-if="props.document.kind === 'repair'">
      <div class="flex flex-col gap-2 mb-3">
        <div class="font-bold text-center">{{ $t('print.repairSlipTitle') }}</div>
        <div class="flex justify-between dk-tabular-numbers">
          <span>{{ $t('print.numberLabel') }} {{ formatPersianDigits(props.document.ticket.ticketNumber) }}</span>
          <span>{{ $t('print.dateLabel') }} {{ formatDate(props.document.ticket.receivedAt) }}</span>
        </div>
        <div>
          {{ $t('print.customerLabel') }} {{ props.document.ticket.customerName }}
          ({{ formatPersianDigits(props.document.ticket.customerPhone) }})
        </div>
        <div>{{ $t('repairs.form.deviceNameLabel') }}: {{ props.document.ticket.deviceName }}</div>
        <div v-if="props.document.ticket.deviceSerial">
          {{ $t('print.serialLabel') }} {{ props.document.ticket.deviceSerial }}
        </div>
        <div>{{ $t('repairs.form.reportedIssueLabel') }}: {{ props.document.ticket.reportedIssue }}</div>

        <table
          v-if="props.document.ticket.parts.length > 0"
          class="w-full border-collapse my-2 dk-tabular-numbers"
        >
          <thead>
            <tr class="border-y border-neutral-300">
              <th class="py-1 text-start">{{ $t('print.itemHeader') }}</th>
              <th class="py-1 text-center">{{ $t('print.quantityHeader') }}</th>
              <th class="py-1 text-end">{{ $t('print.totalHeader') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="part in props.document.ticket.parts" :key="part.id" class="border-b border-neutral-200">
              <td class="py-1">{{ part.productNameSnapshot }}</td>
              <td class="py-1 text-center">{{ formatPersianDigits(part.quantity) }}</td>
              <td class="py-1 text-end">{{ formatPersianCurrency(part.unitSellingPrice * part.quantity) }}</td>
            </tr>
          </tbody>
        </table>

        <div class="flex flex-col gap-1 border-t border-neutral-300 pt-2 dk-tabular-numbers">
          <div class="flex justify-between">
            <span>{{ $t('repairs.form.estimatedCostLabel') }}</span>
            <span>
              {{ formatPersianCurrency(props.document.ticket.estimatedCost) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
          <div class="flex justify-between">
            <span>{{ $t('repairs.form.laborFeeLabel') }}</span>
            <span>
              {{ formatPersianCurrency(props.document.ticket.laborFee) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
          <div class="flex justify-between">
            <span>{{ $t('repairs.details.partsTotalLabel') }}</span>
            <span>
              {{ formatPersianCurrency(props.document.ticket.partsTotal) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
          <div class="flex justify-between">
            <span>{{ $t('repairs.form.depositPaidLabel') }}</span>
            <span>
              {{ formatPersianCurrency(props.document.ticket.depositPaid) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
          <div v-if="props.document.ticket.settlementPaidAmount > 0" class="flex justify-between">
            <span>{{ $t('repairs.details.settledPaidSoFarLabel') }}</span>
            <span>
              {{ formatPersianCurrency(props.document.ticket.settlementPaidAmount) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
          <div class="flex justify-between font-bold border-t border-neutral-200 pt-1">
            <span>{{ $t('repairs.details.finalPayableLabel') }}</span>
            <span>
              {{
                formatPersianCurrency(
                  Math.max(
                    0,
                    props.document.ticket.laborFee +
                      props.document.ticket.partsTotal -
                      props.document.ticket.depositPaid -
                      props.document.ticket.settlementPaidAmount
                  )
                )
              }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </div>
        </div>

        <div class="border-t border-dashed border-neutral-400 pt-6 mt-2 text-center text-xs">
          {{ $t('print.customerSignatureLabel') }}
        </div>
      </div>
    </template>

    <template v-else>
      <div class="flex flex-col gap-2 mb-3">
        <div class="font-bold text-center">{{ $t('print.customerStatementTitle') }}</div>
        <div class="flex justify-between">
          <span>{{ $t('print.customerLabel') }} {{ props.document.history.customer.fullName }}</span>
          <span class="dk-tabular-numbers">{{ formatPersianDigits(props.document.history.customer.phoneNumber) }}</span>
        </div>
        <div class="flex justify-between font-bold border-y border-neutral-300 py-1.5 dk-tabular-numbers">
          <span>{{ $t('print.statementBalanceLabel') }}</span>
          <span>
            {{ formatPersianCurrency(Math.abs(props.document.history.customer.balance)) }}
            {{ $t(configurationStore.currencyLabelKey) }}
            ({{
              props.document.history.customer.balance > 0
                ? $t('customers.ledger.debtorLabel')
                : props.document.history.customer.balance < 0
                  ? $t('customers.ledger.creditorLabel')
                  : $t('customers.ledger.settledLabel')
            }})
          </span>
        </div>
        <div class="font-semibold pt-1">{{ $t('print.statementTransactionsTitle') }}</div>
        <table class="w-full border-collapse dk-tabular-numbers">
          <tbody>
            <tr
              v-for="entry in props.document.history.ledgerEntries.slice(0, 15)"
              :key="entry.id"
              class="border-b border-neutral-200"
            >
              <td class="py-1">{{ ledgerKindLabel(entry.entryKind) }}</td>
              <td class="py-1 text-center">{{ formatDate(entry.createdAt) }}</td>
              <td class="py-1 text-end">{{ formatPersianCurrency(entry.amount) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>

    <p class="text-center border-t border-neutral-300 pt-3 mt-3">{{ $t('print.thankYouNote') }}</p>
  </div>
</template>
