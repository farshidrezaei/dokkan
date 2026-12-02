import { toGregorian, toJalaali } from 'jalaali-js'
import { formatPersianDigits, normalizeDigitsToEnglish } from '~/utils/persianNumbers'

const JALALI_MONTH_NAMES = [
  'فروردین',
  'اردیبهشت',
  'خرداد',
  'تیر',
  'مرداد',
  'شهریور',
  'مهر',
  'آبان',
  'آذر',
  'دی',
  'بهمن',
  'اسفند'
] as const

const TWO_DIGIT_PAD_LENGTH = 2
const FOUR_DIGIT_PAD_LENGTH = 4
const ZERO_PAD_CHARACTER = '0'
const JALALI_SLASH_PATTERN = /^(\d{4})\/(\d{2})\/(\d{2})$/
const ISO_DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/

export interface JalaliDateParts {
  year: number
  month: number
  day: number
}

export function convertGregorianDateToJalali(date: Date): JalaliDateParts {
  const converted = toJalaali(date.getFullYear(), date.getMonth() + 1, date.getDate())
  return {
    year: converted.jy,
    month: converted.jm,
    day: converted.jd
  }
}

export function formatJalaliNumericDate(date: Date): string {
  const parts = convertGregorianDateToJalali(date)
  const monthText = String(parts.month).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  const dayText = String(parts.day).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  return formatPersianDigits(`${parts.year}/${monthText}/${dayText}`)
}

export function formatJalaliReadableDate(date: Date): string {
  const parts = convertGregorianDateToJalali(date)
  const monthName = JALALI_MONTH_NAMES[parts.month - 1] ?? ''
  return `${formatPersianDigits(parts.day)} ${monthName} ${formatPersianDigits(parts.year)}`
}

export function formatIsoDateToJalaliSlug(isoDate: string): string {
  const match = ISO_DATE_PATTERN.exec(isoDate.trim())
  if (!match) {
    return ''
  }
  const year = Number.parseInt(match[1] ?? '0', 10)
  const month = Number.parseInt(match[2] ?? '0', 10)
  const day = Number.parseInt(match[3] ?? '0', 10)
  const jalali = toJalaali(year, month, day)
  const monthText = String(jalali.jm).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  const dayText = String(jalali.jd).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  return `${String(jalali.jy).padStart(FOUR_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)}/${monthText}/${dayText}`
}

export function convertJalaliSlugToIsoDate(jalaliSlug: string): string | null {
  const normalized = normalizeDigitsToEnglish(jalaliSlug.trim())
  const match = JALALI_SLASH_PATTERN.exec(normalized)
  if (!match) {
    return null
  }

  const jalaliYear = Number.parseInt(match[1] ?? '0', 10)
  const jalaliMonth = Number.parseInt(match[2] ?? '0', 10)
  const jalaliDay = Number.parseInt(match[3] ?? '0', 10)

  if (jalaliMonth < 1 || jalaliMonth > 12 || jalaliDay < 1 || jalaliDay > 31) {
    return null
  }

  const gregorian = toGregorian(jalaliYear, jalaliMonth, jalaliDay)
  const roundTrip = toJalaali(gregorian.gy, gregorian.gm, gregorian.gd)
  if (
    roundTrip.jy !== jalaliYear ||
    roundTrip.jm !== jalaliMonth ||
    roundTrip.jd !== jalaliDay
  ) {
    return null
  }

  const yearText = String(gregorian.gy).padStart(FOUR_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  const monthText = String(gregorian.gm).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  const dayText = String(gregorian.gd).padStart(TWO_DIGIT_PAD_LENGTH, ZERO_PAD_CHARACTER)
  return `${yearText}-${monthText}-${dayText}`
}
