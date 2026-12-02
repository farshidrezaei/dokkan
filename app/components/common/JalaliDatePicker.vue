<script setup lang="ts">
import { jalaaliMonthLength, toGregorian, toJalaali } from 'jalaali-js'
import { formatIsoDateToJalaliSlug } from '~/utils/jalaliDate'
import { formatPersianDigits } from '~/utils/persianNumbers'

const WEEKDAY_INDICES = [0, 1, 2, 3, 4, 5, 6] as const

const props = withDefaults(
  defineProps<{
    label?: string
    placeholder?: string
    clearable?: boolean
  }>(),
  { label: '', placeholder: '', clearable: false }
)

const modelValue = defineModel<string>({ default: '' })

const { t } = useI18n()
const isOpen = ref(false)

const initialJalali = computed(() => {
  const today = new Date()
  const fallback = toJalaali(today.getFullYear(), today.getMonth() + 1, today.getDate())
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(modelValue.value.trim())
  if (!match) return { year: fallback.jy, month: fallback.jm }
  const parsed = toJalaali(Number(match[1]), Number(match[2]), Number(match[3]))
  return { year: parsed.jy, month: parsed.jm }
})

const viewYear = ref(initialJalali.value.year)
const viewMonth = ref(initialJalali.value.month)

watch(isOpen, (opened) => {
  if (opened) {
    viewYear.value = initialJalali.value.year
    viewMonth.value = initialJalali.value.month
  }
})

const displayLabel = computed(() => {
  if (!modelValue.value) return props.placeholder || t('common.datePicker.selectDate')
  const slug = formatIsoDateToJalaliSlug(modelValue.value)
  return slug ? formatPersianDigits(slug) : modelValue.value
})

const monthTitle = computed(
  () => `${t(`common.datePicker.months.${viewMonth.value}`)} ${formatPersianDigits(viewYear.value)}`
)

const calendarCells = computed(() => {
  const daysInMonth = jalaaliMonthLength(viewYear.value, viewMonth.value)
  const firstGregorian = toGregorian(viewYear.value, viewMonth.value, 1)
  const firstDate = new Date(firstGregorian.gy, firstGregorian.gm - 1, firstGregorian.gd)
  // JS getDay(): 0=Sun..6=Sat -> Persian Saturday=0..Friday=6
  const startOffset = (firstDate.getDay() + 1) % 7
  const cells: Array<{ day: number | null; iso: string }> = []
  for (let i = 0; i < startOffset; i++) {
    cells.push({ day: null, iso: '' })
  }
  for (let day = 1; day <= daysInMonth; day++) {
    const g = toGregorian(viewYear.value, viewMonth.value, day)
    const iso = `${String(g.gy).padStart(4, '0')}-${String(g.gm).padStart(2, '0')}-${String(g.gd).padStart(2, '0')}`
    cells.push({ day, iso })
  }
  return cells
})

function shiftMonth(delta: number): void {
  let nextMonth = viewMonth.value + delta
  let nextYear = viewYear.value
  if (nextMonth < 1) {
    nextMonth = 12
    nextYear -= 1
  } else if (nextMonth > 12) {
    nextMonth = 1
    nextYear += 1
  }
  viewMonth.value = nextMonth
  viewYear.value = nextYear
}

function selectDay(iso: string): void {
  if (!iso) return
  modelValue.value = iso
  isOpen.value = false
}

function selectToday(): void {
  const now = new Date()
  const iso = `${String(now.getFullYear()).padStart(4, '0')}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`
  modelValue.value = iso
  isOpen.value = false
}
</script>

<template>
  <UPopover v-model:open="isOpen">
    <UButton
      variant="outline"
      color="neutral"
      size="lg"
      icon="i-lucide-calendar"
      class="w-full justify-between whitespace-nowrap dk-tabular-numbers"
      :aria-label="props.label || props.placeholder || $t('common.datePicker.selectDate')"
    >
      <span class="truncate">{{ displayLabel }}</span>
      <UIcon name="i-lucide-chevron-down" class="w-4 h-4 shrink-0 text-[var(--dk-muted)]" />
    </UButton>

    <template #content>
      <div class="w-72 p-3 flex flex-col gap-3 bg-[var(--dk-surface)] text-[var(--dk-foreground)] border border-[var(--dk-border)] rounded-xl shadow-lg">
        <div class="flex items-center justify-between gap-2">
          <UButton variant="ghost" color="neutral" size="sm" icon="i-lucide-chevron-right" @click="shiftMonth(-1)" />
          <span class="font-bold text-sm dk-tabular-numbers">{{ monthTitle }}</span>
          <UButton variant="ghost" color="neutral" size="sm" icon="i-lucide-chevron-left" @click="shiftMonth(1)" />
        </div>

        <div class="grid grid-cols-7 gap-1 text-center text-xs text-[var(--dk-muted)]">
          <span v-for="weekdayIndex in WEEKDAY_INDICES" :key="weekdayIndex" class="py-1 font-semibold">
            {{ $t(`common.datePicker.weekdays.${weekdayIndex}`) }}
          </span>
        </div>

        <div class="grid grid-cols-7 gap-1 text-center dk-tabular-numbers">
          <template v-for="(cell, index) in calendarCells" :key="index">
            <span v-if="cell.day === null" />
            <button
              v-else
              type="button"
              class="h-8 rounded-lg text-sm transition-colors focus:outline-none focus:ring-2 focus:ring-[var(--dk-primary)]"
              :class="
                modelValue === cell.iso
                  ? 'bg-[var(--dk-primary)] text-[var(--dk-primary-foreground)] font-bold'
                  : 'hover:bg-[var(--dk-surface-elevated)]'
              "
              @click="selectDay(cell.iso)"
            >
              {{ formatPersianDigits(cell.day) }}
            </button>
          </template>
        </div>

        <div class="flex items-center justify-between gap-2 border-t border-[var(--dk-border)] pt-2">
          <UButton variant="soft" color="primary" size="xs" @click="selectToday">
            {{ $t('common.datePicker.today') }}
          </UButton>
          <UButton v-if="props.clearable && modelValue" variant="ghost" color="neutral" size="xs" @click="modelValue = ''; isOpen = false">
            {{ $t('common.datePicker.clear') }}
          </UButton>
        </div>
      </div>
    </template>
  </UPopover>
</template>
