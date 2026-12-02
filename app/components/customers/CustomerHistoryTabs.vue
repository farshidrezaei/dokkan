<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui'
import { SaleStatus, type CustomerHistory } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatIsoToJalaliDate, resolveLedgerKindTranslationKey } from '~/utils/customerLedgerLabels'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const enum CustomerHistoryTab {
  Ledger = 'ledger',
  Sales = 'sales',
  Repairs = 'repairs'
}

defineProps<{
  history: CustomerHistory
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const activeHistoryTab = ref<string>(CustomerHistoryTab.Ledger)

const historyTabItems = computed<TabsItem[]>(() => [
  { label: t('customers.ledger.ledgerEntriesTitle'), value: CustomerHistoryTab.Ledger },
  { label: t('customers.ledger.salesHistoryTitle'), value: CustomerHistoryTab.Sales },
  { label: t('customers.ledger.repairsHistoryTitle'), value: CustomerHistoryTab.Repairs }
])
</script>

<template>
  <div class="flex flex-col gap-3 min-w-0">
    <UTabs
      v-model="activeHistoryTab"
      :items="historyTabItems"
      :content="false"
      variant="pill"
      size="md"
    />

    <template v-if="activeHistoryTab === CustomerHistoryTab.Ledger">
      <UEmpty
        v-if="history.ledgerEntries.length === 0"
        icon="i-lucide-receipt"
        :title="$t('common.empty.noResults')"
        variant="subtle"
      />
      <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
        <div
          v-for="entry in history.ledgerEntries"
          :key="entry.id"
          class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
        >
          <span>{{ $t(resolveLedgerKindTranslationKey(entry.entryKind)) }} — {{ formatIsoToJalaliDate(entry.createdAt) }}</span>
          <span class="font-bold">
            {{ formatPersianCurrency(entry.amount) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
      </div>
    </template>

    <template v-else-if="activeHistoryTab === CustomerHistoryTab.Sales">
      <UEmpty
        v-if="history.recentSales.length === 0"
        icon="i-lucide-shopping-bag"
        :title="$t('common.empty.noResults')"
        variant="subtle"
      />
      <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
        <div
          v-for="sale in history.recentSales"
          :key="sale.id"
          class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
        >
          <div class="flex items-center gap-2">
            <span class="font-semibold">{{ $t('sales.invoicePrefix') }} {{ formatPersianDigits(sale.invoiceNumber) }}</span>
            <span class="text-[var(--dk-muted)]">— {{ formatIsoToJalaliDate(sale.createdAt) }}</span>
            <UBadge :color="sale.status === SaleStatus.Voided ? 'error' : 'success'" variant="subtle" size="sm">
              {{ sale.status === SaleStatus.Voided ? $t('sales.statusVoided') : $t('sales.statusCompleted') }}
            </UBadge>
          </div>
          <span class="font-bold">
            {{ formatPersianCurrency(sale.totalAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
      </div>
    </template>

    <template v-else>
      <UEmpty
        v-if="history.repairTickets.length === 0"
        icon="i-lucide-wrench"
        :title="$t('common.empty.noResults')"
        variant="subtle"
      />
      <div v-else class="flex flex-col gap-1.5 max-h-56 overflow-y-auto overflow-x-hidden">
        <div
          v-for="ticket in history.repairTickets"
          :key="ticket.id"
          class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-lg bg-[var(--dk-surface-elevated)] text-sm dk-tabular-numbers"
        >
          <div class="flex items-center gap-2">
            <span class="font-semibold">{{ $t('repairs.ticketPrefix') }} {{ formatPersianDigits(ticket.ticketNumber) }}</span>
            <span>— {{ ticket.deviceName }}</span>
            <span class="text-[var(--dk-muted)]">({{ formatIsoToJalaliDate(ticket.receivedAt) }})</span>
          </div>
          <span class="font-bold">
            {{ formatPersianCurrency(ticket.laborFee + ticket.partsTotal) }} {{ $t(configurationStore.currencyLabelKey) }}
          </span>
        </div>
      </div>
    </template>
  </div>
</template>
