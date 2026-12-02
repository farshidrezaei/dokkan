<script setup lang="ts">
import type { InventoryValuationSummary, TopSellingProductStat } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

defineProps<{
  valuation: InventoryValuationSummary | null
  topProducts: TopSellingProductStat[]
}>()

const configurationStore = useShopConfigurationStore()
</script>

<template>
  <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
    <UCard v-if="valuation">
      <template #header>
        <h3 class="text-base font-bold">{{ $t('reports.valuation.title') }}</h3>
      </template>
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 dk-tabular-numbers">
        <div class="p-3 rounded-xl bg-[var(--dk-surface-elevated)]">
          <div class="text-xs text-[var(--dk-muted)]">{{ $t('reports.valuation.costValue') }}</div>
          <div class="font-bold mt-1">
            {{ formatPersianCurrency(valuation.totalCostValue) }} {{ $t(configurationStore.currencyLabelKey) }}
          </div>
        </div>
        <div class="p-3 rounded-xl bg-[var(--dk-surface-elevated)]">
          <div class="text-xs text-[var(--dk-muted)]">{{ $t('reports.valuation.retailValue') }}</div>
          <div class="font-bold text-[var(--dk-primary)] mt-1">
            {{ formatPersianCurrency(valuation.totalRetailValue) }} {{ $t(configurationStore.currencyLabelKey) }}
          </div>
        </div>
        <div class="p-3 rounded-xl bg-[var(--dk-surface-elevated)]">
          <div class="text-xs text-[var(--dk-muted)]">{{ $t('reports.valuation.totalUnits') }}</div>
          <div class="font-bold mt-1">{{ formatPersianDigits(valuation.totalStockUnits) }}</div>
        </div>
      </div>
    </UCard>

    <UCard>
      <template #header>
        <h3 class="text-base font-bold">{{ $t('reports.topSelling.title') }}</h3>
      </template>
      <UEmpty v-if="topProducts.length === 0" icon="i-lucide-trending-up" :title="$t('common.empty.noResults')" variant="subtle" />
      <div v-else class="flex flex-col gap-2 dk-tabular-numbers">
        <div
          v-for="item in topProducts.slice(0, 5)"
          :key="item.productId"
          class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-[var(--dk-surface-elevated)] text-sm"
        >
          <span class="font-semibold truncate">{{ item.productName }}</span>
          <div class="flex items-center gap-3 shrink-0">
            <UBadge color="primary" variant="subtle" size="sm">
              {{ $t('reports.topSelling.soldCount', { count: formatPersianDigits(item.totalQuantitySold) }) }}
            </UBadge>
            <span class="font-bold">{{ formatPersianCurrency(item.totalRevenue) }}</span>
          </div>
        </div>
      </div>
    </UCard>
  </div>
</template>
