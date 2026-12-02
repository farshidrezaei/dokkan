<script setup lang="ts">
import { SaleStatus, type SaleRecord } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianCurrency, formatPersianDigits } from '~/utils/persianNumbers'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const props = defineProps<{
  sales: SaleRecord[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  'print-sale': [sale: SaleRecord]
  'request-void': [sale: SaleRecord]
}>()

const configurationStore = useShopConfigurationStore()

function formatDate(rawIso: string): string {
  const parsed = new Date(rawIso)
  return Number.isNaN(parsed.getTime()) ? rawIso : formatJalaliReadableDate(parsed)
}
</script>

<template>
  <section class="flex flex-col gap-3">
    <h2 class="text-lg font-bold">{{ $t('sales.recentInvoicesTitle') }}</h2>

    <div v-if="props.isLoading" class="flex flex-col gap-2">
      <USkeleton class="h-16 w-full rounded-2xl" />
      <USkeleton class="h-16 w-full rounded-2xl" />
    </div>

    <div v-else-if="props.sales.length > 0" class="flex flex-col gap-2">
      <UCard v-for="sale in props.sales" :key="sale.id">
        <div class="flex flex-wrap items-center justify-between gap-3 dk-tabular-numbers">
          <div>
            <div class="font-bold">
              {{ $t('sales.invoicePrefix') }} {{ formatPersianDigits(sale.invoiceNumber) }}
              <span v-if="sale.customerName" class="font-normal text-[var(--dk-muted)]">
                — {{ sale.customerName }}
              </span>
            </div>
            <div class="text-xs text-[var(--dk-muted)]">{{ formatDate(sale.createdAt) }}</div>
          </div>

          <div class="flex flex-wrap items-center gap-3">
            <span class="font-bold">
              {{ formatPersianCurrency(sale.totalAmount) }} {{ $t(configurationStore.currencyLabelKey) }}
            </span>
            <UBadge
              :color="sale.status === SaleStatus.Voided ? 'error' : 'success'"
              variant="subtle"
              size="sm"
            >
              {{ sale.status === SaleStatus.Voided ? $t('sales.statusVoided') : $t('sales.statusCompleted') }}
            </UBadge>
            <UButton
              variant="outline"
              color="neutral"
              size="md"
              icon="i-lucide-printer"
              @click="emit('print-sale', sale)"
            >
              {{ $t('common.actions.print') }}
            </UButton>
            <UButton
              v-if="sale.status === SaleStatus.Completed"
              variant="ghost"
              color="error"
              size="md"
              @click="emit('request-void', sale)"
            >
              {{ $t('sales.voidInvoiceButton') }}
            </UButton>
          </div>
        </div>
      </UCard>
    </div>
  </section>
</template>
