<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import BrandMark from '@/components/BrandMark.vue'

interface SessionSummary {
  id: string
  title: string
  originalTitle: string
  parentId: string | null
  agent: string
  model: string | null
  directory: string
  createdAt: number
  updatedAt: number
  userMessageCount: number
  assistantMessageCount: number
  messageCount: number
  file: string
}

interface TranscriptIndex {
  generatedAt: string
  sessionCount: number
  messageCount: number
  sessions: SessionSummary[]
}

interface TextPart {
  type: 'text' | 'reasoning'
  text: string
}

interface ToolPart {
  type: 'tool'
  name: string
  status: string
  input: unknown
  output: string
  error?: string
}

type TranscriptPart = TextPart | ToolPart

interface TranscriptMessage {
  id: string
  role: 'user' | 'assistant'
  createdAt: number
  text?: string
  parts?: TranscriptPart[]
}

interface TranscriptSession extends SessionSummary {
  messages: TranscriptMessage[]
}

interface TranscriptSessionFile {
  generatedAt: string
  session: TranscriptSession
}

interface SessionGroup {
  key: string
  label: string
  sessions: SessionSummary[]
}

const baseUrl = import.meta.env.BASE_URL.endsWith('/')
  ? import.meta.env.BASE_URL
  : `${import.meta.env.BASE_URL}/`

const index = ref<TranscriptIndex | null>(null)
const loadingIndex = ref(true)
const indexError = ref<string | null>(null)
const selectedId = ref<string | null>(null)
const selectedSession = ref<TranscriptSession | null>(null)
const loadingSession = ref(false)
const sessionError = ref<string | null>(null)
const onlyMine = ref(false)
const sessionCache = new Map<string, TranscriptSession>()
let sessionRequest = 0

const dayFormatter = new Intl.DateTimeFormat(undefined, {
  month: 'long',
  day: 'numeric',
  year: 'numeric',
})
const timeFormatter = new Intl.DateTimeFormat(undefined, {
  hour: '2-digit',
  minute: '2-digit',
})
const timestampFormatter = new Intl.DateTimeFormat(undefined, {
  month: 'short',
  day: 'numeric',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
})

function assetUrl(path: string): string {
  return `${baseUrl}${path.replace(/^\//, '')}`
}

function describeError(error: unknown): string {
  if (error instanceof Error && error.message.trim()) return error.message
  if (typeof error === 'string' && error.trim()) return error
  return 'Something went wrong while loading the transcript archive.'
}

async function fetchJson<T>(url: string): Promise<T> {
  const response = await fetch(url)
  if (!response.ok) {
    throw new Error(`Request failed with HTTP ${response.status}`)
  }
  return (await response.json()) as T
}

async function loadIndex() {
  loadingIndex.value = true
  indexError.value = null
  try {
    index.value = await fetchJson<TranscriptIndex>(assetUrl('transcripts/index.json'))
  } catch (error) {
    index.value = null
    indexError.value = describeError(error)
  } finally {
    loadingIndex.value = false
  }
}

async function openSession(session: SessionSummary) {
  selectedId.value = session.id
  sessionError.value = null
  const cached = sessionCache.get(session.id)
  if (cached) {
    selectedSession.value = cached
    loadingSession.value = false
    return
  }

  selectedSession.value = null
  loadingSession.value = true
  const request = ++sessionRequest
  try {
    const payload = await fetchJson<TranscriptSessionFile>(assetUrl(`transcripts/${session.file}`))
    sessionCache.set(session.id, payload.session)
    if (request === sessionRequest) {
      selectedSession.value = payload.session
    }
  } catch (error) {
    if (request === sessionRequest) {
      sessionError.value = describeError(error)
    }
  } finally {
    if (request === sessionRequest) {
      loadingSession.value = false
    }
  }
}

function retrySelected() {
  const summary = index.value?.sessions.find((session) => session.id === selectedId.value)
  if (summary) void openSession(summary)
}

function dayKey(timestamp: number): string {
  const date = new Date(timestamp)
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(
    date.getDate(),
  ).padStart(2, '0')}`
}

function formatTime(timestamp: number): string {
  return timeFormatter.format(new Date(timestamp))
}

function formatTimestamp(timestamp: number): string {
  return timestampFormatter.format(new Date(timestamp))
}

function truncatePreview(value: string, length = 110): string {
  const normalized = value.replace(/\s+/g, ' ').trim()
  if (normalized.length <= length) return normalized
  return `${normalized.slice(0, length - 1).trimEnd()}…`
}

function toolPreview(part: ToolPart): string {
  const input = part.input
  if (input && typeof input === 'object') {
    const record = input as Record<string, unknown>
    for (const key of ['command', 'path', 'query', 'url', 'id', 'code']) {
      const value = record[key]
      if (typeof value === 'string' && value.trim()) {
        return truncatePreview(value)
      }
    }
  }
  if (typeof input === 'string') return truncatePreview(input)
  return ''
}

function prettyInput(value: unknown): string {
  if (value === null || value === undefined) return ''
  if (typeof value === 'string') return value
  try {
    return JSON.stringify(value, null, 2)
  } catch {
    return String(value)
  }
}

const generatedLabel = computed(() => {
  if (!index.value?.generatedAt) return '—'
  const date = new Date(index.value.generatedAt)
  if (Number.isNaN(date.getTime())) return index.value.generatedAt
  return timestampFormatter.format(date)
})

const sessionGroups = computed<SessionGroup[]>(() => {
  const groups: SessionGroup[] = []
  for (const session of index.value?.sessions ?? []) {
    const key = dayKey(session.updatedAt)
    const current = groups[groups.length - 1]
    if (!current || current.key !== key) {
      groups.push({
        key,
        label: dayFormatter.format(new Date(session.updatedAt)),
        sessions: [session],
      })
    } else {
      current.sessions.push(session)
    }
  }
  return groups
})

const visibleMessages = computed<TranscriptMessage[]>(() => {
  const messages = selectedSession.value?.messages ?? []
  return onlyMine.value ? messages.filter((message) => message.role === 'user') : messages
})

onMounted(() => {
  void loadIndex()
})
</script>

<template>
  <div class="transcripts">
    <header class="bar">
      <RouterLink :to="{ name: 'login' }" class="brand" aria-label="Back to sign in">
        <BrandMark class="brand__mark" />
        <span class="brand__text">
          <span class="brand__name">Carbon credit portfolio</span>
          <span class="brand__meta">Transcript history</span>
        </span>
      </RouterLink>
      <RouterLink :to="{ name: 'login' }" class="bar__back">Back to sign in</RouterLink>
    </header>

    <main class="page">
      <header class="hero">
        <div class="hero__copy">
          <p class="eyebrow">OpenCode transcript archive</p>
          <h1>Transcript history</h1>
          <p class="hero__lead">
            As a recruiter, you may want to review how I work with an LLM. This page exposes the
            full OpenCode transcripts recorded in this project directory — the prompts I wrote, the
            assistant’s replies, its reasoning and every tool call it made.
          </p>
          <p class="hero__note">
            Sessions are grouped individually. Pick a session to read its transcript, filter the
            view to only my messages, or download the complete archive as a JSON file.
          </p>
        </div>

        <div class="hero__actions">
          <a
            class="download"
            :href="assetUrl('transcripts/all.json')"
            download="opencode-transcripts.json"
          >
            <svg
              class="download__icon"
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
              focusable="false"
            >
              <path d="M8 2v8M4.5 6.5 8 10l3.5-3.5M3 13h10" />
            </svg>
            <span>Download all transcripts</span>
            <span class="download__meta">JSON</span>
          </a>

          <dl v-if="index" class="stats">
            <div>
              <dt>Sessions</dt>
              <dd>{{ index.sessionCount }}</dd>
            </div>
            <div>
              <dt>Messages</dt>
              <dd>{{ index.messageCount }}</dd>
            </div>
            <div>
              <dt>Generated</dt>
              <dd>{{ generatedLabel }}</dd>
            </div>
          </dl>
        </div>
      </header>

      <div v-if="loadingIndex" class="state" role="status" aria-live="polite">
        Reading transcript archive…
      </div>

      <div v-else-if="indexError" class="state state--error" role="alert">
        <p class="state__title">Could not load the transcript archive.</p>
        <p class="state__detail">{{ indexError }}</p>
        <button type="button" class="retry" @click="loadIndex">Try again</button>
      </div>

      <div v-else-if="!index || index.sessions.length === 0" class="state">
        <p class="state__title">No transcripts found.</p>
        <p class="state__detail">
          No OpenCode sessions were recorded in this project directory when this build ran.
        </p>
      </div>

      <div v-else class="workspace">
        <aside class="session-panel" aria-labelledby="session-list-title">
          <header class="panel-head">
            <h2 id="session-list-title">Sessions</h2>
            <span class="panel-head__meta">{{ index.sessionCount }} total</span>
          </header>

          <div class="session-groups">
            <section
              v-for="group in sessionGroups"
              :key="group.key"
              class="session-group"
              :aria-labelledby="`day-${group.key}`"
            >
              <h3 :id="`day-${group.key}`" class="session-group__label">{{ group.label }}</h3>
              <ul class="session-list">
                <li v-for="session in group.sessions" :key="session.id">
                  <button
                    type="button"
                    class="session"
                    :class="{ 'is-active': selectedId === session.id }"
                    :aria-pressed="selectedId === session.id"
                    :title="session.originalTitle"
                    @click="openSession(session)"
                  >
                    <span class="session__top">
                      <span class="session__title">{{ session.title }}</span>
                      <span v-if="session.parentId" class="session__badge">Subagent</span>
                    </span>
                    <span class="session__meta">
                      <span>{{ formatTime(session.updatedAt) }}</span>
                      <span aria-hidden="true">·</span>
                      <span
                        >{{ session.userMessageCount }}
                        {{ session.userMessageCount === 1 ? 'prompt' : 'prompts' }}</span
                      >
                      <span aria-hidden="true">·</span>
                      <span
                        >{{ session.messageCount }}
                        {{ session.messageCount === 1 ? 'message' : 'messages' }}</span
                      >
                    </span>
                  </button>
                </li>
              </ul>
            </section>
          </div>
        </aside>

        <section class="reader" aria-label="Transcript">
          <div v-if="!selectedId" class="reader__empty">
            <p class="reader__empty-title">Select a session</p>
            <p class="reader__empty-note">
              Pick a session from the list to open its full transcript.
            </p>
          </div>

          <div v-else-if="loadingSession" class="reader__loading" role="status" aria-live="polite">
            Loading transcript…
          </div>

          <div v-else-if="sessionError" class="state state--error reader__error" role="alert">
            <p class="state__title">Could not load this transcript.</p>
            <p class="state__detail">{{ sessionError }}</p>
            <button type="button" class="retry" @click="retrySelected">Try again</button>
          </div>

          <template v-else-if="selectedSession">
            <header class="reader__head">
              <div class="reader__title-wrap">
                <p class="reader__eyebrow">
                  {{ selectedSession.parentId ? 'Subagent session' : 'Session' }}
                </p>
                <h2>{{ selectedSession.title }}</h2>
              </div>
              <dl class="reader__meta">
                <div>
                  <dt>Recorded</dt>
                  <dd>{{ formatTimestamp(selectedSession.createdAt) }}</dd>
                </div>
                <div>
                  <dt>Agent</dt>
                  <dd>{{ selectedSession.agent }}</dd>
                </div>
                <div v-if="selectedSession.model">
                  <dt>Model</dt>
                  <dd>{{ selectedSession.model }}</dd>
                </div>
                <div>
                  <dt>Session ID</dt>
                  <dd class="mono">{{ selectedSession.id }}</dd>
                </div>
              </dl>
            </header>

            <div class="reader__toolbar">
              <label class="filter">
                <input v-model="onlyMine" type="checkbox" class="filter__input" />
                <span class="filter__label">Only show my messages</span>
              </label>
              <p class="reader__count" role="status">
                {{ visibleMessages.length }} of {{ selectedSession.messages.length }} messages
              </p>
            </div>

            <ol v-if="visibleMessages.length" class="messages">
              <li
                v-for="message in visibleMessages"
                :key="message.id"
                class="message"
                :class="`message--${message.role}`"
              >
                <header class="message__head">
                  <span class="message__role">
                    {{ message.role === 'user' ? 'My message' : 'Assistant' }}
                  </span>
                  <time class="message__time" :datetime="new Date(message.createdAt).toISOString()">
                    {{ formatTimestamp(message.createdAt) }}
                  </time>
                </header>

                <div v-if="message.role === 'user'" class="message__text">{{ message.text }}</div>

                <div v-else-if="message.parts?.length" class="parts">
                  <template v-for="(part, partIndex) in message.parts" :key="partIndex">
                    <div v-if="part.type === 'text'" class="part-text">{{ part.text }}</div>

                    <details v-else-if="part.type === 'reasoning'" class="disclosure reasoning">
                      <summary>Reasoning</summary>
                      <div class="disclosure__body">{{ part.text }}</div>
                    </details>

                    <details v-else-if="part.type === 'tool'" class="disclosure tool">
                      <summary class="tool__summary">
                        <span class="tool__name">{{ part.name }}</span>
                        <span class="tool__status" :class="`tool__status--${part.status}`">
                          {{ part.status }}
                        </span>
                        <span v-if="toolPreview(part)" class="tool__preview">
                          {{ toolPreview(part) }}
                        </span>
                      </summary>
                      <div class="disclosure__body tool__body">
                        <div v-if="part.input !== null" class="tool__block">
                          <p class="tool__label">Input</p>
                          <pre class="code">{{ prettyInput(part.input) }}</pre>
                        </div>
                        <div v-if="part.output" class="tool__block">
                          <p class="tool__label">Output</p>
                          <pre class="code">{{ part.output }}</pre>
                        </div>
                        <div v-if="part.error" class="tool__block">
                          <p class="tool__label">Error</p>
                          <p class="tool__error">{{ part.error }}</p>
                        </div>
                      </div>
                    </details>
                  </template>
                </div>
              </li>
            </ol>

            <p v-else class="reader__empty-note reader__empty-note--inline">
              No messages match this filter.
            </p>
          </template>
        </section>
      </div>
    </main>
  </div>
</template>

<style scoped>
.transcripts {
  min-height: 100vh;
  background: var(--paper);
  color: var(--ink);
}

.bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 13px clamp(20px, 4vw, 48px);
  background: var(--ledger);
  color: var(--on-ledger);
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 11px;
  min-width: 0;
  border-radius: var(--radius);
  color: inherit;
  text-decoration: none;
}

.brand:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 4px;
}

.brand__mark {
  width: 28px;
  height: 28px;
  color: var(--signal);
}

.brand__text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.brand__name {
  font-size: 0.875rem;
  font-weight: 650;
  line-height: 1.25;
  letter-spacing: -0.01em;
  color: var(--on-ledger);
}

.brand__meta {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  line-height: 1.3;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--on-ledger-muted);
}

.bar__back {
  display: inline-flex;
  align-items: center;
  padding: 8px 12px;
  border: 1px solid rgba(238, 244, 228, 0.4);
  border-radius: var(--radius);
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.3;
  color: var(--on-ledger);
  text-decoration: none;
  white-space: nowrap;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.bar__back:hover {
  background: var(--signal);
  border-color: var(--signal);
  color: var(--ledger-deep);
}

.bar__back:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 2px;
}

.page {
  width: 100%;
  max-width: 1360px;
  margin: 0 auto;
  padding: clamp(26px, 4vw, 48px) clamp(20px, 4vw, 48px) 56px;
}

.hero {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 22px 40px;
  padding-bottom: 22px;
  border-bottom: 2px solid var(--ink);
}

.hero__copy {
  max-width: 68ch;
}

.eyebrow,
.reader__eyebrow {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.hero h1 {
  margin-top: 8px;
  font-size: clamp(2rem, 4vw, 3.25rem);
  font-weight: 760;
  line-height: 0.98;
  letter-spacing: -0.035em;
  color: var(--ink);
  text-wrap: balance;
}

.hero__lead {
  margin-top: 14px;
  font-size: 1rem;
  line-height: 1.6;
  color: var(--ink);
}

.hero__note {
  max-width: 62ch;
  margin-top: 8px;
  font-size: 0.875rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.hero__actions {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 16px;
  min-width: min(100%, 280px);
}

.download {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 11px 14px;
  border: 1px solid var(--ledger);
  border-radius: var(--radius);
  background: var(--ledger);
  font-size: 0.875rem;
  font-weight: 600;
  line-height: 1.3;
  color: var(--on-ledger);
  text-decoration: none;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.download:hover {
  background: transparent;
  color: var(--ledger);
}

.download:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.download__icon {
  width: 16px;
  height: 16px;
  flex: none;
}

.download__meta {
  padding: 2px 6px;
  border: 1px solid currentColor;
  border-radius: var(--radius);
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  line-height: 1.2;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  opacity: 0.8;
}

.stats {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 22px;
}

.stats div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.stats dt {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.stats dd {
  font-family: var(--font-mono);
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.4;
  color: var(--ink);
}

.workspace {
  display: grid;
  grid-template-columns: minmax(260px, 320px) minmax(0, 1fr);
  align-items: start;
  gap: 28px;
  margin-top: 28px;
}

.session-panel {
  position: sticky;
  top: 20px;
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 40px);
  overflow: hidden;
  border: 1px solid var(--ink);
  border-radius: var(--radius);
  background: #fafbf6;
  box-shadow: 0 24px 48px -36px rgba(7, 42, 33, 0.55);
}

.panel-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 2px solid var(--ink);
}

.panel-head h2 {
  font-size: 1.0625rem;
  font-weight: 700;
  line-height: 1.4;
  letter-spacing: -0.01em;
}

.panel-head__meta {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  letter-spacing: 0.06em;
  color: var(--ink-soft);
}

.session-groups {
  overflow-y: auto;
  padding-bottom: 8px;
  scrollbar-color: var(--ledger) transparent;
  scrollbar-width: thin;
}

.session-group__label {
  padding: 12px 16px 6px;
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.session-list {
  display: flex;
  flex-direction: column;
}

.session-list li {
  border-top: 1px solid var(--rule);
}

.session {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
  padding: 12px 16px;
  border: 0;
  border-radius: 0;
  background: transparent;
  color: var(--ink);
  text-align: left;
  transition:
    background-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.session:hover {
  background: rgba(11, 58, 45, 0.07);
}

.session:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: -2px;
}

.session.is-active {
  background: var(--ledger);
  color: var(--on-ledger);
}

.session__top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}

.session__title {
  font-size: 0.875rem;
  font-weight: 650;
  line-height: 1.35;
  letter-spacing: -0.005em;
  overflow-wrap: anywhere;
}

.session__badge {
  flex: none;
  padding: 2px 5px;
  border: 1px solid currentColor;
  border-radius: var(--radius);
  font-family: var(--font-mono);
  font-size: 0.5rem;
  font-weight: 600;
  line-height: 1.3;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.session.is-active .session__badge {
  color: var(--signal);
}

.session__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 6px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.45;
  letter-spacing: 0.02em;
  color: var(--ink-soft);
}

.session.is-active .session__meta {
  color: var(--on-ledger-muted);
}

.reader {
  min-width: 0;
  overflow: hidden;
  border: 1px solid var(--ink);
  border-radius: var(--radius);
  background: #fafbf6;
  box-shadow: 0 24px 48px -36px rgba(7, 42, 33, 0.55);
}

.reader__empty,
.reader__loading {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 300px;
  padding: 32px;
  text-align: center;
  color: var(--ink-soft);
}

.reader__empty-title {
  font-size: 1.125rem;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.reader__empty-note {
  max-width: 42ch;
  font-size: 0.875rem;
  line-height: 1.55;
}

.reader__empty-note--inline {
  padding: 22px;
}

.reader__head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px 28px;
  padding: clamp(18px, 3vw, 28px);
  border-bottom: 2px solid var(--ink);
}

.reader__title-wrap {
  min-width: 0;
  max-width: 62ch;
}

.reader__head h2 {
  margin-top: 6px;
  font-size: clamp(1.35rem, 2.4vw, 1.75rem);
  font-weight: 720;
  line-height: 1.12;
  letter-spacing: -0.025em;
  color: var(--ink);
  text-wrap: balance;
  overflow-wrap: anywhere;
}

.reader__meta {
  display: grid;
  gap: 9px 20px;
  min-width: min(100%, 220px);
}

.reader__meta div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.reader__meta dt {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.reader__meta dd {
  font-size: 0.8125rem;
  line-height: 1.45;
  color: var(--ink);
  overflow-wrap: anywhere;
}

.reader__meta dd.mono {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  letter-spacing: -0.01em;
}

.reader__toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px 18px;
  padding: 13px clamp(16px, 3vw, 28px);
  border-bottom: 1px solid var(--rule);
  background: var(--paper);
}

.filter {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.4;
  color: var(--ink);
  cursor: pointer;
}

.filter__input {
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--ledger);
  cursor: pointer;
}

.reader__count {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.4;
  letter-spacing: 0.04em;
  color: var(--ink-soft);
}

.messages {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: clamp(16px, 3vw, 28px);
}

.message {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 15px 17px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: rgba(255, 255, 255, 0.35);
}

.message--user {
  border-color: rgba(11, 58, 45, 0.28);
  background: #e7ebdf;
}

.message__head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 4px 12px;
}

.message__role {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ledger);
}

.message--assistant .message__role {
  color: var(--ink-soft);
}

.message__time {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  line-height: 1.4;
  color: var(--ink-soft);
}

.message__text,
.part-text {
  font-size: 0.875rem;
  line-height: 1.6;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--ink);
}

.parts {
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.disclosure {
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: var(--paper);
}

.disclosure summary {
  padding: 8px 11px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.04em;
  color: var(--ink-soft);
  cursor: pointer;
}

.disclosure summary:hover {
  color: var(--ink);
}

.disclosure[open] summary {
  border-bottom: 1px solid var(--rule);
  color: var(--ink);
}

.disclosure__body {
  max-height: 480px;
  padding: 11px 12px;
  overflow: auto;
  font-size: 0.8125rem;
  line-height: 1.55;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--ink-soft);
}

.tool__summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 8px;
}

.tool__name {
  font-weight: 700;
  color: var(--ink);
  text-transform: uppercase;
  letter-spacing: 0.08em;
}

.tool__status {
  padding: 2px 5px;
  border: 1px solid currentColor;
  border-radius: var(--radius);
  font-size: 0.5rem;
  line-height: 1.3;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.tool__status--completed {
  color: var(--ledger);
}

.tool__status--error {
  color: var(--stamp);
}

.tool__preview {
  flex: 1;
  min-width: 120px;
  overflow: hidden;
  font-size: 0.625rem;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: var(--ink-soft);
}

.tool__body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  white-space: normal;
}

.tool__block {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.tool__label {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.code {
  margin: 0;
  padding: 10px 11px;
  overflow: auto;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: #ffffff;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--ink);
}

.tool__error {
  color: var(--stamp);
  font-size: 0.8125rem;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.state {
  margin-top: 28px;
  padding: 22px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: #fafbf6;
  font-size: 0.9375rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.state--error {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 7px;
}

.state__title {
  font-weight: 650;
  color: var(--ink);
}

.state--error .state__title {
  color: var(--stamp);
}

.state__detail {
  max-width: 52ch;
}

.retry {
  margin-top: 4px;
  padding: 8px 12px;
  border: 1px solid var(--ledger);
  border-radius: var(--radius);
  background: var(--ledger);
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--on-ledger);
  transition:
    background-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.retry:hover {
  background: transparent;
  color: var(--ledger);
}

.reader__error {
  margin: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
}

@media (max-width: 900px) {
  .workspace {
    grid-template-columns: minmax(0, 1fr);
  }

  .session-panel {
    position: static;
    max-height: 360px;
  }
}

@media (max-width: 560px) {
  .bar {
    padding: 12px 18px;
  }

  .brand__name {
    font-size: 0.8125rem;
  }

  .bar__back {
    padding: 7px 9px;
    font-size: 0.75rem;
  }

  .page {
    padding: 24px 18px 40px;
  }

  .hero__actions {
    min-width: 100%;
  }

  .download {
    width: 100%;
    justify-content: center;
  }

  .reader__head,
  .messages {
    padding: 16px;
  }

  .message {
    padding: 13px 14px;
  }

  .tool__preview {
    flex-basis: 100%;
    min-width: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .bar__back,
  .download,
  .session,
  .retry {
    transition: none;
  }
}
</style>
