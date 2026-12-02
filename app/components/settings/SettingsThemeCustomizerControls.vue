<script setup lang="ts">
import { useApplicationTheme } from '~/composables/useApplicationTheme'
import {
  CUSTOMIZER_PRESETS,
  NEUTRAL_COLOR_OPTIONS,
  PRIMARY_COLOR_OPTIONS,
  RADIUS_OPTIONS,
  type NeutralColorName,
  type PrimaryColorName,
  type RadiusTokenValue,
  type ThemeCustomizerPreset
} from '~/utils/themeCustomizer'
import { formatPersianDigits } from '~/utils/persianNumbers'

const { t } = useI18n()
const { primaryColor, neutralColor, radiusToken, applyCustomizerSettings } = useApplicationTheme()

const activePresetId = computed(() => {
  const matched = CUSTOMIZER_PRESETS.find(
    (preset) =>
      preset.primary === primaryColor.value &&
      preset.neutral === neutralColor.value &&
      preset.radius === radiusToken.value
  )
  return matched?.id ?? null
})

const presetItems = computed(() =>
  CUSTOMIZER_PRESETS.map((preset) => ({
    label: t(preset.labelKey),
    value: preset.id
  }))
)

const primaryItems = computed(() =>
  PRIMARY_COLOR_OPTIONS.map((item) => ({
    label: t(item.labelKey),
    value: item.value,
    swatchHex: item.swatchHex
  }))
)

const neutralItems = computed(() =>
  NEUTRAL_COLOR_OPTIONS.map((item) => ({
    label: t(item.labelKey),
    value: item.value,
    swatchHex: item.swatchHex
  }))
)

function selectPreset(presetId: string): void {
  const found: ThemeCustomizerPreset | undefined = CUSTOMIZER_PRESETS.find((p) => p.id === presetId)
  if (found) {
    applyCustomizerSettings(found.primary, found.neutral, found.radius)
  }
}

function selectPrimary(nextPrimary: PrimaryColorName): void {
  applyCustomizerSettings(nextPrimary, neutralColor.value, radiusToken.value)
}

function selectNeutral(nextNeutral: NeutralColorName): void {
  applyCustomizerSettings(primaryColor.value, nextNeutral, radiusToken.value)
}

function selectRadius(nextRadius: RadiusTokenValue): void {
  applyCustomizerSettings(primaryColor.value, neutralColor.value, nextRadius)
}
</script>

<template>
  <div class="flex flex-col gap-4 p-4 rounded-[var(--ui-radius)] border border-[var(--dk-border)] bg-[var(--dk-surface-elevated)]">
    <div class="grid grid-cols-1 md:grid-cols-3 gap-3">
      <UFormField :label="$t('settings.themeCustomizer.presetLabel')">
        <USelect
          :model-value="activePresetId ?? undefined"
          :items="presetItems"
          :placeholder="$t('application.themes.custom')"
          size="lg"
          class="w-full"
          @update:model-value="selectPreset(String($event))"
        />
      </UFormField>

      <UFormField :label="$t('settings.themeCustomizer.primaryLabel')">
        <USelect
          :model-value="primaryColor"
          :items="primaryItems"
          size="lg"
          class="w-full"
          @update:model-value="selectPrimary($event as PrimaryColorName)"
        >
          <template #leading>
            <span
              class="size-3.5 rounded-full border border-[var(--dk-border)] shrink-0"
              :style="{ backgroundColor: PRIMARY_COLOR_OPTIONS.find((c) => c.value === primaryColor)?.swatchHex }"
            />
          </template>
          <template #item-leading="{ item }">
            <span
              class="size-3.5 rounded-full border border-[var(--dk-border)] shrink-0"
              :style="{ backgroundColor: item.swatchHex }"
            />
          </template>
        </USelect>
      </UFormField>

      <UFormField :label="$t('settings.themeCustomizer.neutralLabel')">
        <USelect
          :model-value="neutralColor"
          :items="neutralItems"
          size="lg"
          class="w-full"
          @update:model-value="selectNeutral($event as NeutralColorName)"
        >
          <template #leading>
            <span
              class="size-3.5 rounded-full border border-[var(--dk-border)] shrink-0"
              :style="{ backgroundColor: NEUTRAL_COLOR_OPTIONS.find((c) => c.value === neutralColor)?.swatchHex }"
            />
          </template>
          <template #item-leading="{ item }">
            <span
              class="size-3.5 rounded-full border border-[var(--dk-border)] shrink-0"
              :style="{ backgroundColor: item.swatchHex }"
            />
          </template>
        </USelect>
      </UFormField>
    </div>

    <div class="flex flex-col gap-2">
      <span class="text-sm font-medium">{{ $t('settings.themeCustomizer.radiusLabel') }}</span>
      <div class="flex flex-wrap gap-2">
        <UButton
          v-for="radius in RADIUS_OPTIONS"
          :key="radius"
          size="sm"
          dir="ltr"
          :variant="radiusToken === radius ? 'solid' : 'outline'"
          :color="radiusToken === radius ? 'primary' : 'neutral'"
          class="dk-tabular-numbers"
          @click="selectRadius(radius)"
        >
          {{ formatPersianDigits(radius) }}
        </UButton>
      </div>
    </div>
  </div>
</template>
