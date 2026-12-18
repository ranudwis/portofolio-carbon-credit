import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import TranscriptsView from '@/views/TranscriptsView.vue'

const firstTimestamp = Date.UTC(2026, 11, 17, 10, 0)
const secondTimestamp = Date.UTC(2026, 11, 17, 9, 0)

const summaries = [
  {
    id: 'ses-first',
    title: 'Build the login page',
    originalTitle: 'Build the login page',
    parentId: null,
    agent: 'build',
    model: 'deepseek/deepseek-v4.1-flash-1214#max',
    directory: '.',
    createdAt: firstTimestamp,
    updatedAt: firstTimestamp,
    userMessageCount: 2,
    assistantMessageCount: 1,
    messageCount: 3,
    file: 'sessions/ses-first.json',
  },
  {
    id: 'ses-second',
    title: 'Create admin panel',
    originalTitle: 'Use when the user wants to design a frontend interface',
    parentId: 'ses-first',
    agent: 'general',
    model: 'deepseek/deepseek-v4.1-flash-1214#max',
    directory: '.',
    createdAt: secondTimestamp,
    updatedAt: secondTimestamp,
    userMessageCount: 1,
    assistantMessageCount: 1,
    messageCount: 2,
    file: 'sessions/ses-second.json',
  },
]

const indexFixture = {
  generatedAt: '2026-12-18T00:00:00.000Z',
  sessionCount: summaries.length,
  messageCount: 5,
  sessions: summaries,
}

const firstSessionFixture = {
  generatedAt: indexFixture.generatedAt,
  session: {
    ...summaries[0],
    messages: [
      {
        id: 'msg-1',
        role: 'user',
        createdAt: firstTimestamp,
        text: 'Create a login page for the portfolio.',
      },
      {
        id: 'msg-2',
        role: 'assistant',
        createdAt: firstTimestamp + 1000,
        parts: [
          { type: 'reasoning', text: 'I should inspect the existing router first.' },
          {
            type: 'tool',
            name: 'shell',
            status: 'completed',
            input: { command: 'ls frontend/src' },
            output: 'App.vue\nmain.ts',
          },
          { type: 'text', text: 'I found the existing Vue app and built the login screen.' },
        ],
      },
      {
        id: 'msg-3',
        role: 'user',
        createdAt: firstTimestamp + 2000,
        text: 'Remove the stamp from the login page.',
      },
    ],
  },
}

const secondSessionFixture = {
  generatedAt: indexFixture.generatedAt,
  session: {
    ...summaries[1],
    messages: [
      {
        id: 'msg-a',
        role: 'user',
        createdAt: secondTimestamp,
        text: 'Create the admin panel shell.',
      },
      {
        id: 'msg-b',
        role: 'assistant',
        createdAt: secondTimestamp + 1000,
        parts: [{ type: 'text', text: 'Admin shell created.' }],
      },
    ],
  },
}

function response(payload: unknown, ok = true, status = 200) {
  return {
    ok,
    status,
    json: async () => payload,
  } as Response
}

async function mountTranscripts() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'login', component: { template: '<div />' } },
      { path: '/transcripts', name: 'transcripts', component: TranscriptsView },
    ],
  })
  await router.push('/transcripts')
  await router.isReady()
  const wrapper = mount(TranscriptsView, { global: { plugins: [router] } })
  await flushPromises()
  return { wrapper, router }
}

describe('TranscriptsView', () => {
  beforeEach(() => {
    const fetchMock = vi.fn<(input: RequestInfo | URL) => Promise<Response>>(async (input) => {
      const url = String(input)
      if (url.endsWith('transcripts/index.json')) return response(indexFixture)
      if (url.endsWith('transcripts/sessions/ses-first.json')) return response(firstSessionFixture)
      if (url.endsWith('transcripts/sessions/ses-second.json')) {
        return response(secondSessionFixture)
      }
      return response({}, false, 404)
    })
    vi.stubGlobal('fetch', fetchMock)
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('explains the archive, groups sessions, and links the JSON download', async () => {
    const { wrapper } = await mountTranscripts()

    expect(wrapper.get('h1').text()).toBe('Transcript history')
    expect(wrapper.text()).toContain(
      'As a recruiter, you may want to review how I work with an LLM',
    )
    expect(wrapper.text()).toContain('full OpenCode transcripts recorded in this project directory')
    expect(wrapper.text()).toContain('Pick a session from the list to open its full transcript.')

    const download = wrapper.get('a.download')
    expect(download.attributes('href')).toBe('/transcripts/all.json')
    expect(download.attributes('download')).toBe('opencode-transcripts.json')
    expect(download.text()).toContain('Download all transcripts')

    expect(wrapper.findAll('.session-group')).toHaveLength(1)
    const sessionButtons = wrapper.findAll('button.session')
    expect(sessionButtons.map((button) => button.text())).toEqual([
      expect.stringContaining('Build the login page'),
      expect.stringContaining('Create admin panel'),
    ])
    expect(sessionButtons[1]?.text()).toContain('Subagent')
  })

  it('opens a transcript on click and filters it to only the user messages', async () => {
    const { wrapper } = await mountTranscripts()

    await wrapper
      .findAll('button.session')
      .find((button) => button.text().includes('Build the login page'))
      ?.trigger('click')
    await flushPromises()

    expect(fetch).toHaveBeenCalledWith('/transcripts/sessions/ses-first.json')
    expect(wrapper.get('.reader__head h2').text()).toBe('Build the login page')
    expect(wrapper.findAll('.message')).toHaveLength(3)
    expect(wrapper.text()).toContain('Create a login page for the portfolio.')
    expect(wrapper.text()).toContain('I found the existing Vue app and built the login screen.')
    expect(wrapper.text()).toContain('Remove the stamp from the login page.')
    expect(wrapper.find('.reasoning').exists()).toBe(true)
    expect(wrapper.get('.tool__name').text()).toBe('shell')
    expect(wrapper.get('.reader__count').text()).toBe('3 of 3 messages')

    const filter = wrapper.get('.filter__input')
    await filter.setValue(true)

    expect(wrapper.findAll('.message')).toHaveLength(2)
    expect(wrapper.findAll('.message--user')).toHaveLength(2)
    expect(wrapper.findAll('.message--assistant')).toHaveLength(0)
    expect(wrapper.text()).not.toContain('I found the existing Vue app')
    expect(wrapper.text()).toContain('Remove the stamp from the login page.')
    expect(wrapper.get('.reader__count').text()).toBe('2 of 3 messages')

    await filter.setValue(false)
    expect(wrapper.findAll('.message')).toHaveLength(3)
  })

  it('switches to another session when it is clicked', async () => {
    const { wrapper } = await mountTranscripts()

    await wrapper
      .findAll('button.session')
      .find((button) => button.text().includes('Create admin panel'))
      ?.trigger('click')
    await flushPromises()

    expect(wrapper.get('.reader__head h2').text()).toBe('Create admin panel')
    expect(wrapper.text()).toContain('Create the admin panel shell.')
    expect(wrapper.text()).toContain('Admin shell created.')
    expect(wrapper.get('.reader__count').text()).toBe('2 of 2 messages')
  })
})
