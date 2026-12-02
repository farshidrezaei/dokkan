<script setup lang="ts">
import type { CategoryRecord } from '~/types/domain'

defineProps<{
  categories: CategoryRecord[]
}>()

const searchQuery = defineModel<string>('searchQuery', { required: true })
const selectedCategoryId = defineModel<string>('selectedCategoryId', { required: true })
const shouldShowStaleOnly = defineModel<boolean>('shouldShowStaleOnly', { required: true })
const shouldShowLowStockOnly = defineModel<boolean>('shouldShowLowStockOnly', { required: true })
const shouldShowArchived = defineModel<boolean>('shouldShowArchived', { required: true })
</script>

<template>
  <div class="flex flex-col gap-4">
    <UInput
      v-model="searchQuery"
      size="xl"
      icon="i-lucide-search"
      :placeholder="$t('inventory.searchPlaceholder')"
      class="w-full"
    />

    <div class="flex flex-wrap items-center gap-2">
      <UButton
        size="md"
        :variant="selectedCategoryId === '' ? 'solid' : 'outline'"
        :color="selectedCategoryId === '' ? 'primary' : 'neutral'"
        @click="selectedCategoryId = ''"
      >
        {{ $t('common.labels.all') }}
      </UButton>
      <UButton
        v-for="category in categories"
        :key="category.id"
        size="md"
        :variant="selectedCategoryId === category.id ? 'solid' : 'outline'"
        :color="selectedCategoryId === category.id ? 'primary' : 'neutral'"
        @click="selectedCategoryId = category.id"
      >
        {{ category.name }}
      </UButton>

      <div class="ms-auto flex flex-wrap items-center gap-4">
        <USwitch v-model="shouldShowStaleOnly" :label="$t('inventory.showStaleOnly')" />
        <USwitch v-model="shouldShowLowStockOnly" :label="$t('inventory.showLowStockOnly')" />
        <USwitch v-model="shouldShowArchived" :label="$t('inventory.showArchived')" />
      </div>
    </div>
  </div>
</template>
