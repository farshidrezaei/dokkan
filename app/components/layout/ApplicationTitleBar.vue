<script setup lang="ts">
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { useWindowControls } from '~/composables/useWindowControls'

const configurationStore = useShopConfigurationStore()
const {
  isWindowMaximized,
  minimizeWindow,
  toggleMaximizeWindow,
  closeWindow
} = useWindowControls()
</script>

<template>
  <header
    class="dk-no-print relative z-20 h-12 shrink-0 select-none border-b border-[var(--dk-border)] bg-[var(--dk-surface-elevated)] flex items-center justify-between"
  >
    <div
      data-tauri-drag-region
      class="flex-1 h-full flex items-center gap-3 px-4 min-w-0 cursor-default"
      @dblclick="toggleMaximizeWindow"
    >
      <div
        data-tauri-drag-region
        class="h-8 w-8 rounded-lg bg-[var(--dk-primary)] text-[var(--dk-primary-foreground)] flex items-center justify-center shrink-0 pointer-events-none"
      >
        <UIcon name="i-lucide-store" class="w-4 h-4" />
      </div>

      <span
        data-tauri-drag-region
        class="text-base font-bold text-[var(--dk-foreground)] truncate pointer-events-none"
      >
        {{ configurationStore.configuration.shopName || $t('application.name') }}
      </span>

      <UBadge color="success" variant="subtle" size="sm" class="pointer-events-none hidden sm:inline-flex">
        {{ $t('application.offlineBadge') }}
      </UBadge>
    </div>

    <div class="flex items-center h-full shrink-0">
      <UButton
        variant="ghost"
        color="neutral"
        size="md"
        square
        icon="i-lucide-minus"
        class="h-full w-11 rounded-none justify-center"
        :aria-label="$t('window.minimize')"
        :title="$t('window.minimize')"
        @click="minimizeWindow"
      />

      <UButton
        variant="ghost"
        color="neutral"
        size="md"
        square
        :icon="isWindowMaximized ? 'i-lucide-copy' : 'i-lucide-square'"
        class="h-full w-11 rounded-none justify-center"
        :aria-label="isWindowMaximized ? $t('window.restore') : $t('window.maximize')"
        :title="isWindowMaximized ? $t('window.restore') : $t('window.maximize')"
        @click="toggleMaximizeWindow"
      />

      <UButton
        variant="ghost"
        color="error"
        size="md"
        square
        icon="i-lucide-x"
        class="h-full w-11 rounded-none justify-center hover:bg-[var(--dk-danger)] hover:text-[var(--dk-danger-foreground)]"
        :aria-label="$t('window.close')"
        :title="$t('window.close')"
        @click="closeWindow"
      />
    </div>
  </header>
</template>
