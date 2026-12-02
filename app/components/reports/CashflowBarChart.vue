<script setup lang="ts">
import type { CashflowSeriesPoint } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  series: CashflowSeriesPoint[]
}>()

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const activePointIndex = ref<number | null>(null)

const activePoint = computed(() =>
  activePointIndex.value !== null ? props.series[activePointIndex.value] ?? null : null
)

const maximumValue = computed(() => {
  let highest = 1
  for (const point of props.series) {
    highest = Math.max(highest, point.incomeAmount, point.expenseAmount)
  }
  return highest
})

function barHeightPercentage(amount: number): number {
  if (amount <= 0) {
    return 0
  }
  return Math.max(4, Math.round((amount / maximumValue.value) * 100))
}

function buildPointAriaLabel(point: CashflowSeriesPoint): string {
  const currencyLabel = t(configurationStore.currencyLabelKey)
  return `${formatPersianDigits(point.label)} — ${t('reports.metrics.salesIncome')}: ${formatPersianCurrency(point.incomeAmount)} ${currencyLabel} — ${t('reports.metrics.totalExpenses')}: ${formatPersianCurrency(point.expenseAmount)} ${currencyLabel}`
}
</script>

<template>
  <UCard>
    <div class="flex flex-col gap-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h2 class="text-lg font-bold">{{ $t('reports.chartTitle') }}</h2>
        <div class="flex items-center gap-4 text-sm">
          <span class="flex items-center gap-2">
            <span class="w-3 h-3 rounded-sm bg-[var(--dk-success)]" aria-hidden="true" />
            {{ $t('reports.metrics.salesIncome') }}
          </span>
          <span class="flex items-center gap-2">
            <span class="w-3 h-3 rounded-sm bg-[var(--dk-danger)]" aria-hidden="true" />
            {{ $t('reports.metrics.totalExpenses') }}
          </span>
        </div>
      </div>

      <UEmpty
        v-if="props.series.length === 0"
        icon="i-lucide-bar-chart-3"
        :title="$t('reports.chartEmpty')"
        variant="subtle"
      />

      <div v-else class="flex flex-col gap-4">
        <div
          aria-live="polite"
          class="min-h-11 px-4 py-2.5 rounded-xl bg-[var(--dk-surface-elevated)] border border-[var(--dk-border)] flex flex-wrap items-center justify-between gap-3 text-sm dk-tabular-numbers"
        >
          <template v-if="activePoint">
            <span class="font-bold">{{ formatPersianDigits(activePoint.label) }}</span>
            <span class="text-[var(--dk-success)] font-medium">
              {{ $t('reports.metrics.salesIncome') }}:
              {{ formatPersianCurrency(activePoint.incomeAmount) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
            <span class="text-[var(--dk-danger)] font-medium">
              {{ $t('reports.metrics.totalExpenses') }}:
              {{ formatPersianCurrency(activePoint.expenseAmount) }}
              {{ $t(configurationStore.currencyLabelKey) }}
            </span>
          </template>
          <span v-else class="text-[var(--dk-muted)]">
            {{ $t('reports.chartHoverHint') }}
          </span>
        </div>

        <div class="h-64 flex items-end gap-2 overflow-x-auto pb-2 border-b border-[var(--dk-border)]">
          <button
            v-for="(point, index) in props.series"
            :key="point.label"
            type="button"
            class="flex-1 min-w-16 h-full p-1 rounded-xl flex flex-col items-center justify-end gap-2 cursor-pointer transition-colors hover:bg-[var(--dk-surface-elevated)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--dk-primary)]"
            :class="activePointIndex === index ? 'bg-[var(--dk-surface-elevated)]' : ''"
            :aria-label="buildPointAriaLabel(point)"
            @mouseenter="activePointIndex = index"
            @mouseleave="activePointIndex = null"
            @focus="activePointIndex = index"
            @blur="activePointIndex = null"
            @click="activePointIndex = index"
          >
            <div class="w-full flex-1 flex items-end justify-center gap-1.5 px-1">
              <div
                class="w-4 sm:w-5 rounded-t-md bg-[var(--dk-success)] transition-all duration-200 motion-reduce:transition-none"
                :style="{ height: `${barHeightPercentage(point.incomeAmount)}%` }"
              />
              <div
                class="w-4 sm:w-5 rounded-t-md bg-[var(--dk-danger)] transition-all duration-200 motion-reduce:transition-none"
                :style="{ height: `${barHeightPercentage(point.expenseAmount)}%` }"
              />
            </div>
            <span class="text-xs text-[var(--dk-muted)] dk-tabular-numbers truncate max-w-full">
              {{ formatPersianDigits(point.label) }}
            </span>
          </button>
        </div>
      </div>
    </div>
  </UCard>
</template>
