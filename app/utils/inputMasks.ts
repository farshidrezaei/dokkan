import { formatPersianDigits, normalizeDigitsToEnglish } from '~/utils/persianNumbers'

const NON_DIGIT_PATTERN = /[^\d]/g
const MAXIMUM_PHONE_DIGITS = 15
const MAXIMUM_PIN_DIGITS = 8
const MAXIMUM_JALALI_DATE_DIGITS = 8

export function unmaskPhoneDigits(rawInput: string): string {
  const normalized = normalizeDigitsToEnglish(rawInput.trim())
  const hasLeadingPlus = normalized.startsWith('+')
  const digits = normalized.replace(NON_DIGIT_PATTERN, '').slice(0, MAXIMUM_PHONE_DIGITS)
  return hasLeadingPlus ? `+${digits}` : digits
}

export function formatMaskedPhoneDisplay(rawDigits: string): string {
  const cleaned = unmaskPhoneDigits(rawDigits)
  if (!cleaned) {
    return ''
  }

  if (cleaned.startsWith('+')) {
    return formatPersianDigits(cleaned)
  }

  if (cleaned.startsWith('09')) {
    const part1 = cleaned.slice(0, 4)
    const part2 = cleaned.slice(4, 7)
    const part3 = cleaned.slice(7, 11)
    const extra = cleaned.slice(11)
    const grouped = [part1, part2, part3, extra].filter((segment) => segment.length > 0).join(' ')
    return formatPersianDigits(grouped)
  }

  if (cleaned.startsWith('0')) {
    const part1 = cleaned.slice(0, 3)
    const part2 = cleaned.slice(3, 7)
    const part3 = cleaned.slice(7, 11)
    const extra = cleaned.slice(11)
    const grouped = [part1, part2, part3, extra].filter((segment) => segment.length > 0).join(' ')
    return formatPersianDigits(grouped)
  }

  return formatPersianDigits(cleaned)
}

export function maskPinDigits(rawInput: string): string {
  return normalizeDigitsToEnglish(rawInput)
    .replace(NON_DIGIT_PATTERN, '')
    .slice(0, MAXIMUM_PIN_DIGITS)
}

export function maskBarcodeValue(rawInput: string): string {
  const normalized = normalizeDigitsToEnglish(rawInput)
  return normalized.replace(/[\s\u0000-\u001F\u007F]/g, '')
}

export function formatMaskedJalaliDateDisplay(rawInput: string): string {
  const digits = normalizeDigitsToEnglish(rawInput)
    .replace(NON_DIGIT_PATTERN, '')
    .slice(0, MAXIMUM_JALALI_DATE_DIGITS)

  const year = digits.slice(0, 4)
  const month = digits.slice(4, 6)
  const day = digits.slice(6, 8)
  const formatted = [year, month, day].filter((segment) => segment.length > 0).join('/')
  return formatPersianDigits(formatted)
}
