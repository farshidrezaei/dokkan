export default defineNuxtConfig({
  compatibilityDate: '2025-07-15',
  devtools: { enabled: false },
  ssr: false,

  modules: [
    '@nuxt/ui',
    '@nuxtjs/i18n',
    '@pinia/nuxt'
  ],

  css: ['~/assets/css/main.css'],

  icon: {
    provider: 'none',
    fallbackToApi: false,
    mode: 'svg',
    clientBundle: {
      scan: {
        globInclude: ['app/**/*.{vue,ts}']
      },
      sizeLimitKb: 512
    }
  },

  app: {
    head: {
      htmlAttrs: {
        lang: 'fa',
        dir: 'rtl'
      }
    }
  },

  colorMode: {
    preference: 'light',
    fallback: 'light',
    classSuffix: ''
  },

  i18n: {
    defaultLocale: 'fa',
    strategy: 'no_prefix',
    langDir: 'locales',
    locales: [
      {
        code: 'fa',
        language: 'fa-IR',
        dir: 'rtl',
        file: 'fa.json'
      }
    ]
  },

  typescript: {
    strict: true,
    typeCheck: false
  },

  vite: {
    clearScreen: false,
    server: {
      strictPort: true
    }
  }
})
