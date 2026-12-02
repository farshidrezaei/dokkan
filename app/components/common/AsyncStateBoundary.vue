<script setup lang="ts">
interface AsyncStateBoundaryProps {
  isLoading: boolean
  errorMessage?: string | null
  isEmpty?: boolean
  emptyTitle?: string
  emptyDescription?: string
  emptyIcon?: string
  skeletonCount?: number
  skeletonHeightClass?: string
}

const props = withDefaults(defineProps<AsyncStateBoundaryProps>(), {
  errorMessage: null,
  isEmpty: false,
  emptyTitle: '',
  emptyDescription: '',
  emptyIcon: 'i-lucide-inbox',
  skeletonCount: 4,
  skeletonHeightClass: 'h-16'
})

const emit = defineEmits<{
  retry: []
}>()

const { t } = useI18n()
</script>

<template>
  <div v-if="props.isLoading" class="flex flex-col gap-3">
    <slot name="loading">
      <USkeleton
        v-for="index in props.skeletonCount"
        :key="index"
        :class="['w-full rounded-xl', props.skeletonHeightClass]"
      />
    </slot>
  </div>

  <div
    v-else-if="props.errorMessage"
    class="rounded-2xl border border-[var(--dk-danger)]/40 bg-[var(--dk-surface)] p-6 flex flex-col items-center text-center gap-3"
  >
    <UIcon name="i-lucide-alert-triangle" class="w-8 h-8 text-[var(--dk-danger)]" />
    <p class="text-base font-medium text-[var(--dk-foreground)]">
      {{ props.errorMessage }}
    </p>
    <UButton
      color="neutral"
      variant="outline"
      icon="i-lucide-rotate-cw"
      :label="t('common.actions.retry')"
      @click="emit('retry')"
    />
  </div>

  <div
    v-else-if="props.isEmpty"
    class="rounded-2xl border border-dashed border-[var(--dk-border)] bg-[var(--dk-surface)] p-8 flex flex-col items-center text-center gap-2"
  >
    <slot name="empty">
      <UIcon :name="props.emptyIcon" class="w-10 h-10 text-[var(--dk-muted)]" />
      <p class="text-base font-semibold text-[var(--dk-foreground)]">
        {{ props.emptyTitle || t('common.empty.noResults') }}
      </p>
      <p v-if="props.emptyDescription" class="text-sm text-[var(--dk-muted)]">
        {{ props.emptyDescription }}
      </p>
    </slot>
  </div>

  <slot v-else />
</template>
