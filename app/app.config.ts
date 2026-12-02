export default defineAppConfig({
  ui: {
    colors: {
      primary: 'teal',
      neutral: 'slate'
    },
    button: {
      slots: {
        base: 'cursor-pointer font-medium transition-colors rounded-[var(--ui-radius)]'
      }
    },
    input: {
      slots: {
        base: 'rounded-[var(--ui-radius)]'
      }
    },
    select: {
      slots: {
        base: 'rounded-[var(--ui-radius)]'
      }
    },
    modal: {
      slots: {
        overlay: 'fixed inset-0 bg-black/60 backdrop-blur-[2px]',
        content:
          'bg-[var(--dk-surface)] border border-[var(--dk-border)] shadow-2xl rounded-[calc(var(--ui-radius)*1.75)] flex flex-col overflow-hidden focus:outline-none',
        body: 'flex-1 p-4 sm:p-6 overflow-y-auto overflow-x-hidden'
      }
    },
    card: {
      slots: {
        root: 'bg-[var(--dk-surface)] border border-[var(--dk-border)] rounded-[calc(var(--ui-radius)*1.5)] shadow-xs'
      }
    },
    table: {
      slots: {
        thead: 'bg-[var(--dk-surface-elevated)]/80',
        th: 'text-[var(--dk-muted)] font-semibold text-sm',
        tr: 'hover:bg-[var(--dk-surface-elevated)]/50 transition-colors'
      }
    }
  }
})
