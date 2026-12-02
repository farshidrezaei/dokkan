<script setup lang="ts">
import { useReports } from '~/composables/useReports'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'

const configurationStore = useShopConfigurationStore()
const { dashboardSummary, isLoading, loadDashboardSummary } = useReports()

onMounted(() => {
  void loadDashboardSummary()
})

const summaryMetrics = computed(() => {
  const summary = dashboardSummary.value
  const metrics = [
    {
      key: 'todaySales',
      labelKey: 'dashboard.summary.todaySales',
      value: formatPersianCurrency(summary?.todaySalesTotal ?? 0),
      suffixKey: configurationStore.currencyLabelKey,
      icon: 'i-lucide-banknote'
    },
    {
      key: 'todayExpenses',
      labelKey: 'dashboard.summary.todayExpenses',
      value: formatPersianCurrency(summary?.todayExpensesTotal ?? 0),
      suffixKey: configurationStore.currencyLabelKey,
      icon: 'i-lucide-receipt'
    },
    {
      key: 'stalePrices',
      labelKey: 'dashboard.summary.stalePrices',
      value: formatPersianDigits(summary?.stalePricesCount ?? 0),
      suffixKey: '',
      icon: 'i-lucide-alert-triangle'
    },
    {
      key: 'lowStock',
      labelKey: 'dashboard.summary.lowStock',
      value: formatPersianDigits(summary?.lowStockCount ?? 0),
      suffixKey: '',
      icon: 'i-lucide-package'
    }
  ]

  if (configurationStore.configuration.hasRepairsModule) {
    metrics.splice(2, 0, {
      key: 'readyRepairs',
      labelKey: 'dashboard.summary.readyRepairs',
      value: formatPersianDigits(summary?.readyRepairsCount ?? 0),
      suffixKey: '',
      icon: 'i-lucide-phone-call'
    })
  }

  return metrics
})

const quickActionRoutes = computed(() => {
  const actions = [
    {
      to: '/sales',
      titleKey: 'dashboard.quickActions.newSaleTitle',
      descriptionKey: 'dashboard.quickActions.newSaleDescription',
      icon: 'i-lucide-shopping-cart'
    },
    {
      to: '/inventory',
      titleKey: 'dashboard.quickActions.inventoryTitle',
      descriptionKey: 'dashboard.quickActions.inventoryDescription',
      icon: 'i-lucide-package'
    },
    {
      to: '/reports',
      titleKey: 'dashboard.quickActions.reportsTitle',
      descriptionKey: 'dashboard.quickActions.reportsDescription',
      icon: 'i-lucide-bar-chart-3'
    }
  ]

  if (configurationStore.configuration.hasRepairsModule) {
    actions.splice(1, 0, {
      to: '/repairs',
      titleKey: 'dashboard.quickActions.newRepairTitle',
      descriptionKey: 'dashboard.quickActions.newRepairDescription',
      icon: 'i-lucide-wrench'
    })
  }

  return actions
})
</script>

<template>
  <div class="flex flex-col gap-8 max-w-6xl mx-auto">
    <CommonModulePageHeader title-key="dashboard.title" subtitle-key="dashboard.description" />

    <section
      class="grid grid-cols-1 sm:grid-cols-2 gap-4"
      :class="summaryMetrics.length === 5 ? 'lg:grid-cols-5' : 'lg:grid-cols-4'"
    >
      <template v-if="isLoading">
        <UCard v-for="slotIndex in (configurationStore.configuration.hasRepairsModule ? 5 : 4)" :key="slotIndex">
          <div class="flex flex-col gap-3">
            <USkeleton class="h-5 w-28" />
            <USkeleton class="h-8 w-36" />
          </div>
        </UCard>
      </template>

      <template v-else>
        <UCard v-for="metric in summaryMetrics" :key="metric.key">
          <div class="flex flex-col gap-2">
            <div class="flex items-center justify-between text-[var(--dk-muted)]">
              <span class="text-sm font-medium">{{ $t(metric.labelKey) }}</span>
              <UIcon :name="metric.icon" class="w-5 h-5" aria-hidden="true" />
            </div>
            <div class="text-2xl font-bold dk-tabular-numbers text-[var(--dk-foreground)]">
              {{ metric.value }}
              <span v-if="metric.suffixKey" class="text-sm font-normal text-[var(--dk-muted)]">
                {{ $t(metric.suffixKey) }}
              </span>
            </div>
          </div>
        </UCard>
      </template>
    </section>

    <section class="flex flex-col gap-4">
      <h2 class="text-xl font-semibold text-[var(--dk-foreground)]">
        {{ $t('dashboard.quickActionsTitle') }}
      </h2>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <NuxtLink
          v-for="action in quickActionRoutes"
          :key="action.to"
          :to="action.to"
          class="group block rounded-2xl focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--dk-primary)]"
        >
          <UCard class="h-full group-hover:border-[var(--dk-primary)] transition-colors">
            <div class="flex items-center gap-4">
              <div
                class="h-12 w-12 rounded-xl bg-[var(--dk-surface-elevated)] text-[var(--dk-primary)] flex items-center justify-center shrink-0"
              >
                <UIcon :name="action.icon" class="w-6 h-6" aria-hidden="true" />
              </div>
              <div class="flex flex-col gap-1 min-w-0 flex-1">
                <span class="text-lg font-bold text-[var(--dk-foreground)]">
                  {{ $t(action.titleKey) }}
                </span>
                <span class="text-sm text-[var(--dk-muted)]">
                  {{ $t(action.descriptionKey) }}
                </span>
              </div>
              <UIcon
                name="i-lucide-chevron-left"
                class="w-5 h-5 text-[var(--dk-muted)] group-hover:text-[var(--dk-primary)] shrink-0 transition-colors"
                aria-hidden="true"
              />
            </div>
          </UCard>
        </NuxtLink>
      </div>
    </section>

    <UAlert
      :title="$t('dashboard.backupBanner.title')"
      :description="
        dashboardSummary?.isWeeklyBackupHealthy ?? configurationStore.hasWeeklyBackup
          ? $t('dashboard.backupBanner.healthy')
          : $t('dashboard.backupBanner.needsAttention')
      "
      :color="
        dashboardSummary?.isWeeklyBackupHealthy ?? configurationStore.hasWeeklyBackup
          ? 'success'
          : 'warning'
      "
      variant="soft"
      icon="i-lucide-shield-check"
    />
  </div>
</template>
