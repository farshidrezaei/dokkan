<script setup lang="ts">
import { ConfirmationTier } from '~/types/domain'

const HOLD_DURATION_MILLISECONDS = 1400
const HOLD_TICK_MILLISECONDS = 40

const props = withDefaults(
  defineProps<{
    open: boolean
    tier?: ConfirmationTier
    titleKey: string
    descriptionKey: string
    confirmLabelKey?: string
    expectedKeyword?: string
    isSubmitting?: boolean
    isDanger?: boolean
  }>(),
  {
    tier: ConfirmationTier.Standard,
    confirmLabelKey: 'common.actions.confirm',
    expectedKeyword: '',
    isSubmitting: false,
    isDanger: true
  }
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()

const typedKeyword = ref('')
const holdProgressPercentage = ref(0)
let holdIntervalHandle: ReturnType<typeof setInterval> | null = null

const isKeywordMatched = computed(
  () => props.tier !== ConfirmationTier.Keyword || typedKeyword.value.trim() === props.expectedKeyword.trim()
)

function stopHoldProgress(): void {
  if (holdIntervalHandle !== null) {
    clearInterval(holdIntervalHandle)
    holdIntervalHandle = null
  }
  holdProgressPercentage.value = 0
}

function startHoldProgress(): void {
  if (props.isSubmitting || props.tier !== ConfirmationTier.Hold) {
    return
  }
  stopHoldProgress()
  const startedAt = Date.now()
  holdIntervalHandle = setInterval(() => {
    const elapsed = Date.now() - startedAt
    const percentage = Math.min(100, Math.round((elapsed / HOLD_DURATION_MILLISECONDS) * 100))
    holdProgressPercentage.value = percentage
    if (percentage >= 100) {
      stopHoldProgress()
      emit('confirm')
    }
  }, HOLD_TICK_MILLISECONDS)
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      typedKeyword.value = ''
      stopHoldProgress()
    }
  }
)

onBeforeUnmount(() => {
  stopHoldProgress()
})
</script>

<template>
  <UModal
    :open="props.open"
    :ui="{ overlay: 'z-[75]', content: 'z-[75]' }"
    @update:open="emit('update:open', $event)"
  >
    <template #content>
      <div
        class="w-full min-w-0 p-6 flex flex-col gap-5 bg-[var(--dk-surface)] text-[var(--dk-foreground)] max-h-[88vh] overflow-y-auto overflow-x-hidden"
      >
        <div class="flex items-start justify-between gap-3 min-w-0">
          <div class="flex items-center gap-3 min-w-0">
            <div
              class="h-10 w-10 rounded-xl flex items-center justify-center shrink-0"
              :class="
                props.isDanger
                  ? 'bg-[var(--dk-surface-elevated)] text-[var(--dk-danger)]'
                  : 'bg-[var(--dk-surface-elevated)] text-[var(--dk-warning)]'
              "
            >
              <UIcon name="i-lucide-shield-alert" class="w-5 h-5" />
            </div>
            <h3 class="text-lg font-bold min-w-0">{{ $t(props.titleKey) }}</h3>
          </div>

          <UButton
            variant="ghost"
            color="neutral"
            icon="i-lucide-x"
            class="shrink-0"
            :aria-label="$t('common.actions.close')"
            @click="emit('update:open', false)"
          />
        </div>

        <p class="text-base text-[var(--dk-muted)] leading-relaxed">
          {{ $t(props.descriptionKey) }}
        </p>

        <div v-if="props.tier === ConfirmationTier.Keyword" class="flex flex-col gap-2">
          <p class="text-sm font-medium text-[var(--dk-danger)]">
            {{ $t('common.confirmations.typeKeywordHint') }}
            <span class="font-bold underline px-1">{{ props.expectedKeyword }}</span>
          </p>
          <UInput v-model="typedKeyword" size="xl" class="w-full" />
        </div>

        <div v-if="props.tier === ConfirmationTier.Hold" class="flex flex-col gap-2">
          <p class="text-sm text-[var(--dk-warning)] font-medium">
            {{ $t('common.confirmations.holdPrompt') }}
          </p>
          <div class="h-2.5 w-full rounded-full bg-[var(--dk-surface-elevated)] overflow-hidden">
            <div
              class="h-full bg-[var(--dk-primary)] transition-all duration-75"
              :style="{ width: `${holdProgressPercentage}%` }"
            />
          </div>
        </div>

        <div class="flex items-center justify-end gap-3 pt-2 border-t border-[var(--dk-border)]">
          <UButton
            variant="outline"
            color="neutral"
            size="lg"
            :disabled="props.isSubmitting"
            @click="emit('update:open', false)"
          >
            {{ $t('common.actions.cancel') }}
          </UButton>

          <UButton
            v-if="props.tier === ConfirmationTier.Hold"
            :color="props.isDanger ? 'error' : 'primary'"
            size="lg"
            :loading="props.isSubmitting"
            @mousedown="startHoldProgress"
            @mouseup="stopHoldProgress"
            @mouseleave="stopHoldProgress"
            @touchstart.prevent="startHoldProgress"
            @touchend="stopHoldProgress"
          >
            {{
              holdProgressPercentage > 0
                ? $t('common.confirmations.holdingProgress')
                : $t(props.confirmLabelKey)
            }}
          </UButton>

          <UButton
            v-else
            :color="props.isDanger ? 'error' : 'primary'"
            size="lg"
            :loading="props.isSubmitting"
            :disabled="!isKeywordMatched"
            @click="emit('confirm')"
          >
            {{ $t(props.confirmLabelKey) }}
          </UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
