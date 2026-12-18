import { createApp } from 'vue'
import { createPinia } from 'pinia'
import OpenVue from 'openvue/config'

import App from './App.vue'
import router from './router'
import { seed } from '@/backend/pkg/backend'
import { ClearingPreset } from './theme'
import './assets/base.css'

async function bootstrap() {
  try {
    await seed()
  } catch (error) {
    console.error('Failed to seed backend data', error)
  }

  const app = createApp(App)

  app.use(createPinia())
  app.use(router)
  app.use(OpenVue, {
    ripple: false,
    theme: {
      preset: ClearingPreset,
      options: {
        darkModeSelector: 'none',
      },
    },
  })

  app.mount('#app')
}

void bootstrap()
