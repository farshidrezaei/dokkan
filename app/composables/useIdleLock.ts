import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'

const MILLISECONDS_PER_MINUTE = 60_000
const ACTIVITY_EVENT_NAMES = ['pointerdown', 'keydown', 'mousemove', 'wheel', 'touchstart'] as const

export function useIdleLock() {
  const configurationStore = useShopConfigurationStore()
  let timeoutHandle: ReturnType<typeof setTimeout> | null = null

  function clearIdleTimer(): void {
    if (timeoutHandle !== null) {
      clearTimeout(timeoutHandle)
      timeoutHandle = null
    }
  }

  function scheduleIdleTimer(): void {
    clearIdleTimer()
    const lockMinutes = configurationStore.configuration.autoLockMinutes
    if (
      !import.meta.client ||
      lockMinutes <= 0 ||
      !configurationStore.configuration.isInitialized ||
      configurationStore.isLocked
    ) {
      return
    }

    timeoutHandle = setTimeout(() => {
      configurationStore.setLocked(true)
    }, lockMinutes * MILLISECONDS_PER_MINUTE)
  }

  function handleUserActivity(): void {
    scheduleIdleTimer()
  }

  onMounted(() => {
    if (!import.meta.client) {
      return
    }
    for (const eventName of ACTIVITY_EVENT_NAMES) {
      window.addEventListener(eventName, handleUserActivity, { passive: true })
    }
    scheduleIdleTimer()
  })

  watch(
    () => [
      configurationStore.configuration.autoLockMinutes,
      configurationStore.configuration.isInitialized,
      configurationStore.isLocked
    ],
    () => {
      scheduleIdleTimer()
    }
  )

  onBeforeUnmount(() => {
    clearIdleTimer()
    if (!import.meta.client) {
      return
    }
    for (const eventName of ACTIVITY_EVENT_NAMES) {
      window.removeEventListener(eventName, handleUserActivity)
    }
  })
}
