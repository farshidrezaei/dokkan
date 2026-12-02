const PERSIAN_DIGITS = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'] as const
const ARABIC_INDIC_DIGITS = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'] as const

const UNITS_WORDS = ['', 'یک', 'دو', 'سه', 'چهار', 'پنج', 'شش', 'هفت', 'هشت', 'نه'] as const
const TEENS_WORDS = [
  'ده',
  'یازده',
  'دوازده',
  'سیزده',
  'چهارده',
  'پانزده',
  'شانزده',
  'هفده',
  'هجده',
  'نوزده'
] as const
const TENS_WORDS = ['', '', 'بیست', 'سی', 'چهل', 'پنجاه', 'شصت', 'هفتاد', 'هشتاد', 'نود'] as const
const HUNDREDS_WORDS = [
  '',
  'صد',
  'دویست',
  'سیصد',
  'چهارصد',
  'پانصد',
  'ششصد',
  'هفتصد',
  'هشتصد',
  'نهصد'
] as const
const SCALE_WORDS = ['', 'هزار', 'میلیون', 'میلیارد', 'تریلیون'] as const
const ZERO_WORD = 'صفر'
const NEGATIVE_PREFIX = 'منفی'
const CONJUNCTION_WORD = ' و '

const THOUSAND_BASE = 1000
const HUNDRED_BASE = 100
const TEN_BASE = 10
const TWENTY_BOUNDARY = 20

export function normalizeDigitsToEnglish(rawInput: string): string {
  let normalized = ''
  for (const character of rawInput) {
    const persianIndex = PERSIAN_DIGITS.indexOf(character as (typeof PERSIAN_DIGITS)[number])
    if (persianIndex !== -1) {
      normalized += String(persianIndex)
      continue
    }

    const arabicIndex = ARABIC_INDIC_DIGITS.indexOf(character as (typeof ARABIC_INDIC_DIGITS)[number])
    if (arabicIndex !== -1) {
      normalized += String(arabicIndex)
      continue
    }

    normalized += character
  }
  return normalized
}

export function formatPersianDigits(value: number | string): string {
  const stringValue = String(value)
  let formatted = ''
  for (const character of stringValue) {
    const numericDigit = Number(character)
    if (character >= '0' && character <= '9' && Number.isInteger(numericDigit)) {
      formatted += PERSIAN_DIGITS[numericDigit]
    } else {
      formatted += character
    }
  }
  return formatted
}

export function formatPersianCurrency(amount: number): string {
  const rounded = Math.trunc(amount)
  const grouped = new Intl.NumberFormat('en-US').format(rounded)
  return formatPersianDigits(grouped)
}

function convertThreeDigitChunkToWords(chunk: number): string {
  const parts: string[] = []
  const hundreds = Math.floor(chunk / HUNDRED_BASE)
  const remainder = chunk % HUNDRED_BASE

  if (hundreds > 0) {
    const word = HUNDREDS_WORDS[hundreds]
    if (word) {
      parts.push(word)
    }
  }

  if (remainder >= TEN_BASE && remainder < TWENTY_BOUNDARY) {
    const teenWord = TEENS_WORDS[remainder - TEN_BASE]
    if (teenWord) {
      parts.push(teenWord)
    }
  } else {
    const tens = Math.floor(remainder / TEN_BASE)
    const units = remainder % TEN_BASE
    if (tens > 0) {
      const tensWord = TENS_WORDS[tens]
      if (tensWord) {
        parts.push(tensWord)
      }
    }
    if (units > 0) {
      const unitsWord = UNITS_WORDS[units]
      if (unitsWord) {
        parts.push(unitsWord)
      }
    }
  }

  return parts.join(CONJUNCTION_WORD)
}

export function formatAmountInPersianWords(amount: number): string {
  const integerAmount = Math.trunc(amount)
  if (!Number.isFinite(integerAmount) || integerAmount === 0) {
    return ZERO_WORD
  }

  const isNegative = integerAmount < 0
  let remaining = Math.abs(integerAmount)
  const chunkParts: string[] = []
  let scaleIndex = 0

  while (remaining > 0 && scaleIndex < SCALE_WORDS.length) {
    const chunk = remaining % THOUSAND_BASE
    if (chunk > 0) {
      const chunkWords = convertThreeDigitChunkToWords(chunk)
      const scaleWord = SCALE_WORDS[scaleIndex]
      chunkParts.unshift(scaleWord ? `${chunkWords} ${scaleWord}` : chunkWords)
    }
    remaining = Math.floor(remaining / THOUSAND_BASE)
    scaleIndex += 1
  }

  const combined = chunkParts.join(CONJUNCTION_WORD)
  return isNegative ? `${NEGATIVE_PREFIX} ${combined}` : combined
}
