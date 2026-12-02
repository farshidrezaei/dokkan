import { describe, expect, it } from 'vitest'
import {
  THEME_PRESETS,
  WCAG_MINIMUM_BODY_CONTRAST,
  computeWcagContrastRatio,
  isDarkHexColor,
  resolveAccessibleForeground
} from '../../app/utils/themeContrast'

describe('themeContrast', () => {
  it('verifies all curated theme presets meet WCAG >= 4.5:1 body contrast', () => {
    for (const preset of THEME_PRESETS) {
      const surfaceContrast = computeWcagContrastRatio(
        preset.tokens.surface,
        preset.tokens.foreground
      )
      const primaryContrast = computeWcagContrastRatio(
        preset.tokens.primary,
        preset.tokens.primaryForeground
      )
      expect(surfaceContrast).toBeGreaterThanOrEqual(WCAG_MINIMUM_BODY_CONTRAST)
      expect(primaryContrast).toBeGreaterThanOrEqual(WCAG_MINIMUM_BODY_CONTRAST)
    }
  })

  it('detects dark vs light backgrounds and resolves accessible foregrounds', () => {
    expect(isDarkHexColor('#0B1120')).toBe(true)
    expect(isDarkHexColor('#F8FAFC')).toBe(false)
    expect(resolveAccessibleForeground('#0F766E')).toBe('#FFFFFF')
    expect(resolveAccessibleForeground('#FBBF24')).toBe('#0F172A')
  })
})
