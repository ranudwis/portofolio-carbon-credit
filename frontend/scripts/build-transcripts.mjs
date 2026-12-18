import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { DatabaseSync } from 'node:sqlite'

const scriptDirectory = path.dirname(fileURLToPath(import.meta.url))
const frontendDirectory = path.resolve(scriptDirectory, '..')
const repoRoot = path.resolve(frontendDirectory, '..')
const outputDirectory = path.join(frontendDirectory, 'public', 'transcripts')
const databasePath =
  process.env.OPENCODE_DB ?? path.join(homedir(), '.local', 'share', 'opencode', 'opencode.db')

function escapeLike(value) {
  return value.replaceAll('\\', '\\\\').replaceAll('%', '\\%').replaceAll('_', '\\_')
}

function parseJson(value) {
  if (typeof value !== 'string') return null
  try {
    return JSON.parse(value)
  } catch {
    return null
  }
}

function formatModel(model) {
  if (!model || typeof model !== 'object') return null
  const id = typeof model.id === 'string' ? model.id : null
  if (!id) return null
  return model.variant ? `${id}#${model.variant}` : id
}

function truncate(value, length) {
  const normalized = value.replace(/\s+/g, ' ').trim()
  if (normalized.length <= length) return normalized
  return `${normalized.slice(0, length - 1).trimEnd()}…`
}

function deriveTitle(title, messages) {
  const isUsefulTitle =
    typeof title === 'string' &&
    title.trim().length > 0 &&
    title.length <= 90 &&
    !title.startsWith('Use when the user wants to design')

  if (isUsefulTitle) return title.trim()

  const firstUserMessage = messages.find((message) => message.role === 'user')?.text ?? ''
  const handledTask = firstUserMessage.match(/to handle\s+([^\n]+)/i)?.[1]
  if (handledTask) return truncate(handledTask, 90)
  if (firstUserMessage.trim()) return truncate(firstUserMessage, 90)
  return truncate(title || 'Untitled session', 90)
}

function toolOutput(state) {
  const content = state.content
  if (Array.isArray(content)) {
    return content
      .map((item) => {
        if (item?.type === 'text' && typeof item.text === 'string') return item.text
        if (item?.type === 'file') {
          const uri = typeof item.uri === 'string' ? item.uri : ''
          if (uri.startsWith('data:')) return '[binary file omitted]'
          return `[file: ${uri || 'unknown'}]`
        }
        return `[${item?.type ?? 'content'} omitted]`
      })
      .join('\n')
  }
  if (typeof content === 'string') return content
  if (typeof state.output === 'string') return state.output
  if (state.output !== undefined) return JSON.stringify(state.output, null, 2)
  return ''
}

function normalizeToolPart(partData) {
  const state = partData.state && typeof partData.state === 'object' ? partData.state : {}
  const error =
    state.error && typeof state.error === 'object'
      ? typeof state.error.message === 'string'
        ? state.error.message
        : JSON.stringify(state.error)
      : typeof state.error === 'string'
        ? state.error
        : null

  return {
    type: 'tool',
    name: typeof partData.name === 'string' ? partData.name : 'tool',
    status: typeof state.status === 'string' ? state.status : 'unknown',
    input: state.input ?? null,
    output: toolOutput(state),
    ...(error ? { error } : {}),
  }
}

function readSessions() {
  if (!existsSync(databasePath)) {
    console.warn(
      `[transcripts] OpenCode database not found at ${databasePath}; writing an empty archive.`,
    )
    return []
  }

  const db = new DatabaseSync(databasePath, { readOnly: true })

  try {
    const sessions = db
      .prepare(
        `SELECT id, parent_id, title, agent, model, directory, time_created, time_updated
         FROM session_v2
         WHERE directory = ? OR directory LIKE ? ESCAPE '\\'
         ORDER BY time_updated DESC`,
      )
      .all(repoRoot, `${escapeLike(repoRoot)}/%`)

    const messagesBySession = db.prepare(
      `SELECT id, type, time_created, data
       FROM session_message
       WHERE session_id = ? AND type IN ('user', 'assistant')
       ORDER BY seq`,
    )
    const partsBySession = db.prepare(
      `SELECT message_id, ordinal, type, data
       FROM session_part
       WHERE session_id = ?
       ORDER BY message_id, ordinal`,
    )

    const result = []

    for (const session of sessions) {
      const partRows = partsBySession.all(session.id)
      const partsByMessage = new Map()
      for (const partRow of partRows) {
        const parsed = parseJson(partRow.data)
        if (!parsed) continue
        if (!partsByMessage.has(partRow.message_id)) partsByMessage.set(partRow.message_id, [])
        partsByMessage.get(partRow.message_id).push(parsed)
      }

      const messages = []
      let model = formatModel(parseJson(session.model))

      for (const messageRow of messagesBySession.all(session.id)) {
        const messageData = parseJson(messageRow.data) ?? {}
        const createdAt =
          messageData.time && typeof messageData.time.created === 'number'
            ? messageData.time.created
            : messageRow.time_created

        if (messageRow.type === 'user') {
          const text = typeof messageData.text === 'string' ? messageData.text : ''
          if (!text.trim()) continue
          messages.push({
            id: messageRow.id,
            role: 'user',
            createdAt,
            text,
          })
          continue
        }

        if (messageData.model) {
          model = formatModel(messageData.model) ?? model
        }

        const parts = []
        for (const partData of partsByMessage.get(messageRow.id) ?? []) {
          if (partData.type === 'text' && typeof partData.text === 'string') {
            if (partData.text.trim()) parts.push({ type: 'text', text: partData.text })
          } else if (partData.type === 'reasoning' && typeof partData.text === 'string') {
            if (partData.text.trim()) parts.push({ type: 'reasoning', text: partData.text })
          } else if (partData.type === 'tool') {
            parts.push(normalizeToolPart(partData))
          }
        }

        if (parts.length === 0) continue
        messages.push({
          id: messageRow.id,
          role: 'assistant',
          createdAt,
          parts,
        })
      }

      if (messages.length === 0) continue

      const userMessageCount = messages.filter((message) => message.role === 'user').length
      const relativeDirectory = path.relative(repoRoot, session.directory) || '.'

      result.push({
        id: session.id,
        title: deriveTitle(session.title, messages),
        originalTitle: session.title,
        parentId: session.parent_id ?? null,
        agent: session.agent ?? 'build',
        model,
        directory: relativeDirectory,
        createdAt: session.time_created,
        updatedAt: session.time_updated,
        userMessageCount,
        assistantMessageCount: messages.length - userMessageCount,
        messageCount: messages.length,
        file: `sessions/${session.id}.json`,
        messages,
      })
    }

    return result
  } finally {
    db.close()
  }
}

function writeArchive(sessions) {
  const generatedAt = new Date().toISOString()
  rmSync(outputDirectory, { recursive: true, force: true })
  mkdirSync(path.join(outputDirectory, 'sessions'), { recursive: true })

  const summaries = sessions.map(({ messages: _messages, ...summary }) => summary)
  const index = {
    generatedAt,
    sessionCount: sessions.length,
    messageCount: sessions.reduce((total, session) => total + session.messageCount, 0),
    sessions: summaries,
  }

  writeFileSync(path.join(outputDirectory, 'index.json'), JSON.stringify(index, null, 2))
  writeFileSync(
    path.join(outputDirectory, 'all.json'),
    JSON.stringify(
      {
        generatedAt,
        sessionCount: sessions.length,
        messageCount: index.messageCount,
        sessions,
      },
      null,
      2,
    ),
  )

  for (const session of sessions) {
    writeFileSync(
      path.join(outputDirectory, session.file),
      JSON.stringify(
        {
          generatedAt,
          session,
        },
        null,
        2,
      ),
    )
  }

  console.log(
    `[transcripts] Built ${sessions.length} session transcript${sessions.length === 1 ? '' : 's'} (${index.messageCount} messages) into frontend/public/transcripts.`,
  )
}

writeArchive(readSessions())
