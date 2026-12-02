<script setup lang="ts">
import { useIdleLock } from '~/composables/useIdleLock'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const BACKUP_HEALTH_POLL_INTERVAL_MILLISECONDS = 6 * 60 * 60 * 1000

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()
const { loadBootstrapState, refreshWeeklyBackupHealth } = useShopBootstrap()
let backupPollTimer: ReturnType<typeof setInterval> | null = null

useIdleLock()

useHead(() => ({
  title: configurationStore.configuration.shopName || t('application.name')
}))

onMounted(() => {
  void loadBootstrapState()
  if (import.meta.client) {
    backupPollTimer = setInterval(() => {
      void refreshWeeklyBackupHealth()
    }, BACKUP_HEALTH_POLL_INTERVAL_MILLISECONDS)
  }
})

onBeforeUnmount(() => {
  if (backupPollTimer !== null) {
    clearInterval(backupPollTimer)
    backupPollTimer = null
  }
})
</script>

<template>
  <UApp>
    <div v-if="configurationStore.isBootstrapping" class="dk-no-print h-screen flex flex-col overflow-hidden bg-[var(--dk-background)]">
      <LayoutApplicationTitleBar />
      <div class="flex-1 flex items-center justify-center p-8">
        <div class="w-full max-w-md flex flex-col gap-4 p-8 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface)]">
          <USkeleton class="h-12 w-12 rounded-xl mx-auto" />
          <USkeleton class="h-7 w-48 mx-auto" />
          <USkeleton class="h-12 w-full rounded-xl" />
          <USkeleton class="h-12 w-full rounded-xl" />
        </div>
      </div>
    </div>

    <div
      v-else-if="!configurationStore.configuration.isInitialized"
      class="dk-no-print h-screen flex flex-col overflow-hidden bg-[var(--dk-background)]"
    >
      <LayoutApplicationTitleBar />
      <AuthenticationSetupWizard />
    </div>

    <div
      v-else-if="configurationStore.isLocked"
      class="dk-no-print h-screen flex flex-col overflow-hidden bg-[var(--dk-background)]"
    >
      <LayoutApplicationTitleBar />
      <AuthenticationLockScreen />
    </div>

    <template v-else>
      <NuxtLayout>
        <NuxtPage />
      </NuxtLayout>
      <CommonPrintableReceipt />
      <CommonPrintablePreviewModal />
    </template>
  </UApp>
</template>
