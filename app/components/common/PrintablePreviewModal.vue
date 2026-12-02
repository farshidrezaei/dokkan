<script setup lang="ts">
import { PrintPaperProfile } from '~/types/domain'
import { usePrintableDocument } from '~/composables/usePrintableDocument'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { activeDocument, isPreviewModalOpen, isPrinting, executePrint } = usePrintableDocument()

const paperProfileLabel = computed(() => {
  const profile = configurationStore.configuration.printPaperProfile
  if (profile === PrintPaperProfile.Thermal80mm) {
    return t('settings.printProfiles.thermal80mm')
  }
  if (profile === PrintPaperProfile.A5) {
    return t('settings.printProfiles.a5')
  }
  return t('settings.printProfiles.a4')
})
</script>

<template>
  <UModal
    v-model:open="isPreviewModalOpen"
    class="max-w-2xl"
    :ui="{ overlay: 'z-[70]', content: 'z-[70]' }"
  >
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-4 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-center justify-between gap-3 border-b border-[var(--dk-border)] pb-3 min-w-0">
          <div class="flex items-center gap-2 min-w-0">
            <h3 class="text-xl font-bold">{{ $t('print.previewTitle') }}</h3>
            <UBadge color="neutral" variant="subtle" size="md">{{ paperProfileLabel }}</UBadge>
          </div>
          <UButton
            variant="ghost"
            color="neutral"
            icon="i-lucide-x"
            :aria-label="$t('common.actions.close')"
            @click="isPreviewModalOpen = false"
          />
        </div>

        <div
          v-if="activeDocument"
          class="rounded-xl border border-[var(--dk-border)] bg-neutral-100 p-4 overflow-auto max-h-[58vh]"
        >
          <div class="rounded-lg shadow-sm overflow-hidden">
            <CommonPrintableDocumentContent :document="activeDocument" />
          </div>
        </div>

        <div class="flex justify-end gap-2 border-t border-[var(--dk-border)] pt-3">
          <UButton
            color="neutral"
            variant="outline"
            size="lg"
            @click="isPreviewModalOpen = false"
          >
            {{ $t('common.actions.close') }}
          </UButton>
          <UButton
            color="primary"
            size="lg"
            icon="i-lucide-printer"
            :loading="isPrinting"
            @click="executePrint"
          >
            {{ $t('print.confirmPrintButton') }}
          </UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
