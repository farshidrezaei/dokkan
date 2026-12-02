<script setup lang="ts">
import { ThemeMode } from '~/types/domain'

const props = defineProps<{
  activeThemeMode: ThemeMode
  isSaving: boolean
}>()

const emit = defineEmits<{
  'select-mode': [mode: ThemeMode]
  save: []
}>()
</script>

<template>
  <UCard>
    <div class="flex flex-col gap-5">
      <div class="flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-[var(--dk-border)]">
        <div class="flex flex-col gap-1">
          <h2 class="text-lg font-bold">{{ $t('settings.appearanceTitle') }}</h2>
          <p class="text-sm text-[var(--dk-muted)]">{{ $t('settings.themeContrastNote') }}</p>
        </div>

        <div class="flex items-center gap-2 p-1 rounded-[var(--ui-radius)] bg-[var(--dk-surface-elevated)] border border-[var(--dk-border)]">
          <UButton
            :variant="props.activeThemeMode !== ThemeMode.Dark ? 'solid' : 'ghost'"
            :color="props.activeThemeMode !== ThemeMode.Dark ? 'primary' : 'neutral'"
            size="md"
            icon="i-lucide-sun"
            @click="emit('select-mode', ThemeMode.Light)"
          >
            {{ $t('application.themes.light') }}
          </UButton>
          <UButton
            :variant="props.activeThemeMode === ThemeMode.Dark ? 'solid' : 'ghost'"
            :color="props.activeThemeMode === ThemeMode.Dark ? 'primary' : 'neutral'"
            size="md"
            icon="i-lucide-moon"
            @click="emit('select-mode', ThemeMode.Dark)"
          >
            {{ $t('application.themes.dark') }}
          </UButton>
        </div>
      </div>

      <SettingsThemeCustomizerControls />

      <div class="p-4 rounded-[calc(var(--ui-radius)*1.5)] bg-[var(--dk-surface-elevated)] border border-[var(--dk-border)] flex flex-wrap items-center justify-between gap-4">
        <div class="flex flex-col gap-1">
          <span class="text-xs font-medium text-[var(--dk-muted)]">{{ $t('settings.themePreview.title') }}</span>
          <span class="text-base font-bold text-[var(--dk-foreground)]">{{ $t('settings.themePreview.sampleHeading') }}</span>
          <span class="text-sm text-[var(--dk-muted)]">{{ $t('settings.themePreview.sampleMuted') }}</span>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <UBadge color="primary" variant="subtle" size="md">
            {{ $t('settings.themePreview.sampleBadge') }}
          </UBadge>
          <UButton type="button" color="neutral" variant="outline" size="md">
            {{ $t('common.actions.cancel') }}
          </UButton>
          <UButton type="button" color="primary" size="md">
            {{ $t('settings.themePreview.sampleButton') }}
          </UButton>
        </div>
      </div>

      <div class="flex justify-end pt-3 border-t border-[var(--dk-border)]">
        <UButton type="button" color="primary" size="xl" :loading="props.isSaving" @click="emit('save')">
          {{ $t('common.actions.save') }}
        </UButton>
      </div>
    </div>
  </UCard>
</template>
