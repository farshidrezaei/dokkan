<script setup lang="ts">
import { usePrintableDocument } from '~/composables/usePrintableDocument'

const { activeDocument } = usePrintableDocument()
</script>

<template>
  <Teleport to="body">
    <div v-if="activeDocument" class="dk-print-only">
      <CommonPrintableDocumentContent :document="activeDocument" />
    </div>
  </Teleport>
</template>
