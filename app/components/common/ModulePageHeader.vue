<script setup lang="ts">
defineProps<{
  titleKey: string
  subtitleKey?: string
}>()
</script>

<template>
  <header class="flex flex-wrap items-center justify-between gap-4 border-b border-[var(--dk-border)] pb-4">
    <div class="flex flex-col gap-1">
      <h1 class="text-2xl font-bold text-[var(--dk-foreground)]">
        {{ $t(titleKey) }}
      </h1>
      <p v-if="subtitleKey" class="text-sm text-[var(--dk-muted)]">
        {{ $t(subtitleKey) }}
      </p>
    </div>

    <div class="flex items-center gap-3">
      <slot name="actions" />
    </div>
  </header>
</template>
