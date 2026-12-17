import { createApp } from 'vue'
import { createPinia } from 'pinia'
import OpenVue from 'openvue/config'
import Aura from '@openvue/themes/aura'

import App from './App.vue'
import router from './router'
import { seed } from '@/backend/pkg/backend'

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
    theme: {
      preset: Aura,
    },
  })

  app.mount('#app')
}

void bootstrap()
