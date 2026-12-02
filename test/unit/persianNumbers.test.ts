import { describe, expect, it } from 'vitest'
import {
  formatAmountInPersianWords,
  formatPersianCurrency,
  formatPersianDigits,
  normalizeDigitsToEnglish
} from '~/utils/persianNumbers'

describe('persianNumbers', () => {
  it('normalizes Persian and Arabic digits to English ASCII digits', () => {
    const cases: Array<[string, string]> = [
      ['۱۲۳۴', '1234'],
      ['٠٩١٢٣٤٥٦٧٨٩', '09123456789'],
      ['12۳۴5', '12345']
    ]

    for (const [input, expected] of cases) {
      expect(normalizeDigitsToEnglish(input)).toBe(expected)
    }
  })

  it('formats numbers with Persian digits and grouping', () => {
    expect(formatPersianDigits(1405)).toBe('۱۴۰۵')
    expect(formatPersianCurrency(250000)).toBe('۲۵۰,۰۰۰')
  })

  it('converts amounts to readable Persian words', () => {
    const cases: Array<[number, string]> = [
      [0, 'صفر'],
      [1500, 'یک هزار و پانصد'],
      [250000, 'دویست و پنجاه هزار'],
      [1200000, 'یک میلیون و دویست هزار']
    ]

    for (const [amount, expectedWords] of cases) {
      expect(formatAmountInPersianWords(amount)).toBe(expectedWords)
    }
  })
})
