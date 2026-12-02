<script setup lang="ts">
import type { NavigationMenuItem } from '@nuxt/ui'
import { useShopConfigurationStore } from '~/stores/useShopConfigurationStore'
import { formatJalaliReadableDate } from '~/utils/jalaliDate'

const { t } = useI18n()
const configurationStore = useShopConfigurationStore()

const isSidebarOpen = ref(true)
const isGlobalSearchOpen = ref(false)
const todayJalaliLabel = computed(() => formatJalaliReadableDate(new Date()))

function handleGlobalKeydown(event: KeyboardEvent): void {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault()
    isGlobalSearchOpen.value = true
  }
}

onMounted(() => {
  if (import.meta.client) {
    window.addEventListener('keydown', handleGlobalKeydown)
  }
})

onBeforeUnmount(() => {
  if (import.meta.client) {
    window.removeEventListener('keydown', handleGlobalKeydown)
  }
})

const navigationItems = computed<NavigationMenuItem[]>(() => {
  const items: NavigationMenuItem[] = [
    {
      label: t('navigation.dashboard'),
      icon: 'i-lucide-layout-dashboard',
      to: '/'
    },
    {
      label: t('navigation.sales'),
      icon: 'i-lucide-shopping-cart',
      to: '/sales'
    },
    {
      label: t('navigation.invoices'),
      icon: 'i-lucide-receipt',
      to: '/invoices'
    },
    {
      label: t('navigation.inventory'),
      icon: 'i-lucide-package',
      to: '/inventory'
    },
    {
      label: t('navigation.customers'),
      icon: 'i-lucide-users',
      to: '/customers'
    },
    {
      label: t('navigation.reports'),
      icon: 'i-lucide-bar-chart-3',
      to: '/reports'
    },
    {
      label: t('navigation.backup'),
      icon: 'i-lucide-hard-drive-download',
      to: '/backup'
    },
    {
      label: t('navigation.settings'),
      icon: 'i-lucide-settings',
      to: '/settings'
    }
  ]

  if (configurationStore.configuration.hasRepairsModule) {
    items.splice(2, 0, {
      label: t('navigation.repairs'),
      icon: 'i-lucide-wrench',
      to: '/repairs'
    })
  }

  return items
})

function handleLockApplication(): void {
  configurationStore.setLocked(true)
}
</script>

<template>
  <div class="dk-no-print h-screen flex flex-col overflow-hidden bg-[var(--dk-surface-elevated)] text-[var(--dk-foreground)]">
    <a
      href="#main-content"
      class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:start-2 focus:z-50 focus:px-4 focus:py-2 focus:rounded-xl focus:bg-[var(--dk-primary)] focus:text-[var(--dk-primary-foreground)] focus:font-bold"
    >
      {{ $t('navigation.skipToMain') }}
    </a>

    <LayoutApplicationTitleBar />

    <div class="relative flex-1 min-h-0 flex overflow-hidden">
      <USidebar
        v-model:open="isSidebarOpen"
        variant="inset"
        collapsible="icon"
        rail
        :ui="{
          gap: 'h-full',
          container: 'absolute inset-y-0 h-full',
          inner: 'bg-transparent divide-transparent',
          body: 'py-2'
        }"
      >
        <template #default="{ state }">
          <UNavigationMenu
            :key="state"
            :items="navigationItems"
            :collapsed="state === 'collapsed'"
            orientation="vertical"
            highlight
            :ui="{
              link: 'py-2.5 text-base font-medium rounded-xl'
            }"
          />
        </template>

        <template #footer="{ state }">
          <div class="flex flex-col gap-3 w-full border-t border-[var(--dk-border)] pt-3">
            <div
              v-if="state === 'expanded'"
              class="px-2 text-sm text-[var(--dk-muted)] dk-tabular-numbers"
            >
              {{ todayJalaliLabel }}
            </div>

            <UButton
              variant="soft"
              color="neutral"
              size="lg"
              :block="state === 'expanded'"
              :square="state === 'collapsed'"
              icon="i-lucide-lock"
              :label="state === 'collapsed' ? undefined : $t('common.actions.lock')"
              :aria-label="$t('common.actions.lock')"
              @click="handleLockApplication"
            />
          </div>
        </template>
      </USidebar>

      <div
        class="flex-1 min-w-0 flex flex-col overflow-hidden m-2 lg:m-3 lg:ms-0 rounded-2xl border border-[var(--dk-border)] bg-[var(--dk-surface)] shadow-sm"
      >
        <div class="h-12 shrink-0 flex items-center justify-between px-4 border-b border-[var(--dk-border)]">
          <div class="flex items-center gap-2">
            <UButton
              icon="i-lucide-panel-right"
              color="neutral"
              variant="ghost"
              size="md"
              :aria-label="$t('navigation.toggleSidebar')"
              @click="isSidebarOpen = !isSidebarOpen"
            />
            <span class="text-sm text-[var(--dk-muted)] dk-tabular-numbers lg:hidden">
              {{ todayJalaliLabel }}
            </span>
          </div>

          <div class="flex items-center gap-2">
            <UButton
              variant="outline"
              color="neutral"
              size="sm"
              icon="i-lucide-search"
              @click="isGlobalSearchOpen = true"
            >
              {{ $t('common.actions.searchShortcut') }}
            </UButton>
            <UBadge color="success" variant="subtle" size="sm">
              {{ $t('application.offlineBadge') }}
            </UBadge>
          </div>
        </div>

        <main id="main-content" tabindex="-1" class="flex-1 min-h-0 p-4 sm:p-6 lg:p-8 overflow-y-auto bg-[var(--dk-background)] focus:outline-none">
          <slot />
        </main>
      </div>
    </div>

    <LayoutGlobalSearchModal v-model:open="isGlobalSearchOpen" />
  </div>
</template>
