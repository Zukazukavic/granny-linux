/// <reference types="vite/client" />

import type { SseApi } from '@shared/api'

declare global {
  interface Window {
    sse: SseApi
  }
}

export {}
