<script setup lang="ts">
import { ThemeMode, type ThemeColorTokens } from '~/types/domain'

const props = defineProps<{
  activeThemeMode: ThemeMode
  customTokens: ThemeColorTokens
  isSaving: boolean
}>()

const emit = defineEmits<{
  'select-mode': [mode: ThemeMode]
  'update-custom-color': []
  save: []
}>()

const customTokenFields: Array<{ key: keyof ThemeColorTokens; labelKey: string }> = [
  { key: 'primary', labelKey: 'settings.themeTokens.primary' },
  { key: 'accent', labelKey: 'settings.themeTokens.accent' },
  { key: 'background', labelKey: 'settings.themeTokens.background' },
  { key: 'surface', labelKey: 'settings.themeTokens.surface' },
  { key: 'foreground', labelKey: 'settings.themeTokens.foreground' }
]
</script>

<template>
  <UCard>
    <div class="flex flex-col gap-5">
      <div class="flex flex-col gap-1">
        <h2 class="text-lg font-bold">{{ $t('settings.appearanceTitle') }}</h2>
        <p class="text-sm text-[var(--dk-muted)]">{{ $t('settings.themeContrastNote') }}</p>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <UButton
          :variant="props.activeThemeMode === ThemeMode.Light ? 'solid' : 'outline'"
          color="primary"
          size="xl"
          block
          icon="i-lucide-sun"
          @click="emit('select-mode', ThemeMode.Light)"
        >
          {{ $t('application.themes.light') }}
        </UButton>

        <UButton
          :variant="props.activeThemeMode === ThemeMode.Dark ? 'solid' : 'outline'"
          color="primary"
          size="xl"
          block
          icon="i-lucide-moon"
          @click="emit('select-mode', ThemeMode.Dark)"
        >
          {{ $t('application.themes.dark') }}
        </UButton>

        <UButton
          :variant="props.activeThemeMode === ThemeMode.Custom ? 'solid' : 'outline'"
          color="primary"
          size="xl"
          block
          icon="i-lucide-palette"
          @click="emit('select-mode', ThemeMode.Custom)"
        >
          {{ $t('application.themes.custom') }}
        </UButton>
      </div>

      <div
        v-if="props.activeThemeMode === ThemeMode.Custom"
        class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3 pt-4 border-t border-[var(--dk-border)]"
      >
        <UPopover v-for="field in customTokenFields" :key="field.key">
          <UButton color="neutral" variant="outline" size="lg" block class="justify-start">
            <template #leading>
              <span
                class="size-4 rounded-full border border-[var(--dk-border)] shrink-0"
                :style="{ backgroundColor: props.customTokens[field.key] }"
                aria-hidden="true"
              />
            </template>
            {{ $t(field.labelKey) }}
          </UButton>

          <template #content>
            <UColorPicker
              v-model="props.customTokens[field.key]"
              class="p-3"
              @update:model-value="emit('update-custom-color')"
            />
          </template>
        </UPopover>
      </div>

      <div class="flex justify-end pt-3 border-t border-[var(--dk-border)]">
        <UButton
          type="button"
          color="primary"
          size="xl"
          :loading="props.isSaving"
          @click="emit('save')"
        >
          {{ $t('common.actions.save') }}
        </UButton>
      </div>
    </div>
  </UCard>
</template>
