import { onBeforeUnmount, onMounted } from 'vue'
import { normalizeDigitsToEnglish } from '~/utils/persianNumbers'

const BARCODE_SCAN_MAX_INTERVAL_MILLISECONDS = 65
const BARCODE_MINIMUM_CHARACTER_LENGTH = 4

export function useBarcodeScanner(onBarcodeScanned: (barcodeValue: string) => void) {
  let bufferedCharacters = ''
  let lastKeystrokeTimestamp = 0

  function resetBuffer(): void {
    bufferedCharacters = ''
    lastKeystrokeTimestamp = 0
  }

  function shouldIgnoreTargetElement(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) {
      return false
    }
    const tagName = target.tagName.toLowerCase()
    return tagName === 'textarea' || (tagName === 'input' && target.dataset.allowBarcode !== 'true')
  }

  function handleKeyDown(event: KeyboardEvent): void {
    if (shouldIgnoreTargetElement(event.target)) {
      return
    }

    const currentTimestamp = performance.now()
    if (lastKeystrokeTimestamp > 0 && currentTimestamp - lastKeystrokeTimestamp > BARCODE_SCAN_MAX_INTERVAL_MILLISECONDS) {
      bufferedCharacters = ''
    }

    if (event.key === 'Enter') {
      if (bufferedCharacters.length >= BARCODE_MINIMUM_CHARACTER_LENGTH) {
        event.preventDefault()
        const normalizedBarcode = normalizeDigitsToEnglish(bufferedCharacters.trim())
        resetBuffer()
        onBarcodeScanned(normalizedBarcode)
        return
      }
      resetBuffer()
      return
    }

    if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
      bufferedCharacters += event.key
      lastKeystrokeTimestamp = currentTimestamp
    }
  }

  onMounted(() => {
    window.addEventListener('keydown', handleKeyDown)
  })

  onBeforeUnmount(() => {
    window.removeEventListener('keydown', handleKeyDown)
  })
}
