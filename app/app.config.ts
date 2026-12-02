export default defineAppConfig({
  ui: {
    colors: {
      primary: 'teal',
      neutral: 'slate'
    },
    button: {
      slots: {
        base: 'cursor-pointer font-medium'
      }
    },
    modal: {
      slots: {
        overlay: 'fixed inset-0 bg-black/60 backdrop-blur-[2px]',
        content: 'bg-[var(--dk-surface)] border border-[var(--dk-border)] shadow-2xl rounded-2xl flex flex-col overflow-hidden focus:outline-none',
        body: 'flex-1 p-4 sm:p-6 overflow-y-auto overflow-x-hidden'
      }
    },
    card: {
      slots: {
        root: 'bg-[var(--dk-surface)] border border-[var(--dk-border)] rounded-2xl shadow-xs'
      }
    }
  }
})
