<script setup lang="ts">
import type { PrintablePayload } from '~/composables/usePrintableDocument'
import { PrintPaperProfile } from '~/types/domain'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatPersianDigits } from '~/utils/persianNumbers'

const props = defineProps<{
  document: PrintablePayload
}>()

const configurationStore = useShopConfigurationStore()

const containerWidthClass = computed(() => {
  const profile = configurationStore.configuration.printPaperProfile
  if (profile === PrintPaperProfile.Thermal80mm) return 'max-w-[78mm] text-xs'
  if (profile === PrintPaperProfile.A5) return 'max-w-[148mm] text-sm'
  return 'max-w-[200mm] text-base'
})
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

    <CommonPrintableSaleInvoice v-if="props.document.kind === 'sale'" :sale="props.document.sale" />
    <CommonPrintableRepairSlip v-else-if="props.document.kind === 'repair'" :ticket="props.document.ticket" />
    <CommonPrintableCustomerStatement v-else :history="props.document.history" />

    <p class="text-center border-t border-neutral-300 pt-3 mt-3">{{ $t('print.thankYouNote') }}</p>
  </div>
</template>
