<script setup lang="ts">
import { useApplicationNotifications } from '~/composables/useApplicationNotifications'
import { useIdleLock } from '~/composables/useIdleLock'
import { useShopBootstrap } from '~/composables/useShopBootstrap'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const BACKUP_HEALTH_POLL_INTERVAL_MILLISECONDS = 6 * 60 * 60 * 1000

const { t } = useI18n()
const { notifyError } = useApplicationNotifications()
const configurationStore = useShopConfigurationStore()
const { loadBootstrapState, refreshWeeklyBackupHealth } = useShopBootstrap()
const capturedError = ref<unknown>(null)
let backupPollTimer: ReturnType<typeof setInterval> | null = null

useIdleLock()

onErrorCaptured((error) => {
  capturedError.value = error
  notifyError(error)
  return false
})

function resetCapturedError(): void {
  capturedError.value = null
}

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
      <div
        v-if="capturedError !== null"
        class="dk-no-print h-screen flex flex-col items-center justify-center p-8 bg-[var(--dk-background)] gap-4 text-center"
      >
        <UIcon name="i-lucide-alert-triangle" class="w-12 h-12 text-[var(--dk-danger)]" />
        <p class="text-lg font-semibold text-[var(--dk-foreground)]">
          {{ t('errors.unexpected') }}
        </p>
        <UButton
          color="primary"
          icon="i-lucide-rotate-cw"
          :label="t('common.actions.retry')"
          @click="resetCapturedError"
        />
      </div>
      <NuxtLayout v-else>
        <NuxtPage />
      </NuxtLayout>
      <CommonPrintableReceipt />
      <CommonPrintablePreviewModal />
    </template>
  </UApp>
</template>
