import {
  getOverview,
  listProjectMap,
  type CreditEvent as BackendCreditEvent,
  type CreditLot as BackendCreditLot,
  type ProjectMapArea as BackendProjectMapArea,
} from '@/backend/pkg/backend'

export type MovementKind = 'issuance' | 'transfer' | 'retirement'

export interface CreditLot {
  projectId: string
  projectName: string
  projectComponentId: string
  projectComponentName: string
  carbonCategoryId: string
  carbonCategoryName: string
  vintage: string
  reportId: string
  periodStart: string
  periodEnd: string
  amount: number
}

export interface CreditEventLine {
  id: string
  projectComponentId: string
  projectComponentName: string
  holdingDelta: number
  retiredDelta: number
}

export interface CreditEvent {
  id: string
  created: string
  kind: MovementKind
  counterparty: string
  reportId: string | null
  periodStart: string | null
  periodEnd: string | null
  holdingDelta: number
  retiredDelta: number
  holdingBalance: number
  retiredBalance: number
  lines: CreditEventLine[]
}

export interface CreditOverview {
  holdingTotal: number
  retiredTotal: number
  holdingLots: CreditLot[]
  retiredLots: CreditLot[]
  events: CreditEvent[]
}

export interface GeoPoint {
  lat: number
  lng: number
}

export interface ProjectMapArea {
  id: string
  projectId: string
  projectName: string
  name: string
  carbonCategoryId: string
  carbonCategoryName: string
  area: GeoPoint[]
}

function mapLot(raw: BackendCreditLot): CreditLot {
  return {
    projectId: raw.project_id,
    projectName: raw.project_name,
    projectComponentId: raw.project_component_id,
    projectComponentName: raw.project_component_name,
    carbonCategoryId: raw.carbon_category_id,
    carbonCategoryName: raw.carbon_category_name,
    vintage: raw.vintage,
    reportId: raw.report_id,
    periodStart: raw.period_start,
    periodEnd: raw.period_end,
    amount: raw.amount,
  }
}

function mapEvent(raw: BackendCreditEvent): CreditEvent {
  const kind: MovementKind =
    raw.kind === 'issuance' || raw.kind === 'retirement' ? raw.kind : 'transfer'

  return {
    id: raw.id,
    created: raw.created,
    kind,
    counterparty: raw.counterparty,
    reportId: raw.report_id ?? null,
    periodStart: raw.period_start ?? null,
    periodEnd: raw.period_end ?? null,
    holdingDelta: raw.holding_delta,
    retiredDelta: raw.retired_delta,
    holdingBalance: raw.holding_balance,
    retiredBalance: raw.retired_balance,
    lines: raw.lines.map((line) => ({
      id: line.id,
      projectComponentId: line.project_component_id,
      projectComponentName: line.project_component_name,
      holdingDelta: line.holding_delta,
      retiredDelta: line.retired_delta,
    })),
  }
}

export async function loadOverview(tenantId: string): Promise<CreditOverview> {
  const raw = await getOverview(tenantId)
  return {
    holdingTotal: raw.holding_total,
    retiredTotal: raw.retired_total,
    holdingLots: raw.holding_lots.map(mapLot),
    retiredLots: raw.retired_lots.map(mapLot),
    events: raw.events.map(mapEvent),
  }
}

function mapArea(raw: BackendProjectMapArea): ProjectMapArea {
  return {
    id: raw.id,
    projectId: raw.project_id,
    projectName: raw.project_name,
    name: raw.name,
    carbonCategoryId: raw.carbon_category_id,
    carbonCategoryName: raw.carbon_category_name,
    area: raw.area.map((point) => ({ lat: point.lat, lng: point.lng })),
  }
}

export async function loadProjectMap(tenantId: string): Promise<ProjectMapArea[]> {
  const raw = await listProjectMap(tenantId)
  return raw.map(mapArea)
}

const creditFormatter = new Intl.NumberFormat('en-US', {
  maximumFractionDigits: 0,
})

const MONTHS_SHORT = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
]

const MONTHS_LONG = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
]

interface IsoParts {
  year: number
  month: number
  day: number
  hour: number | null
  minute: number | null
}

function isoParts(iso: string): IsoParts | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}):(\d{2}))?/.exec(iso)
  if (!match) return null
  return {
    year: Number(match[1]),
    month: Number(match[2]),
    day: Number(match[3]),
    hour: match[4] === undefined ? null : Number(match[4]),
    minute: match[5] === undefined ? null : Number(match[5]),
  }
}

export function formatCredits(value: number): string {
  return creditFormatter.format(value === 0 ? 0 : value)
}

export function formatSignedCredits(value: number): string {
  if (value === 0) return formatCredits(0)
  return `${value > 0 ? '+' : '−'}${creditFormatter.format(Math.abs(value))}`
}

export function formatCompactCredits(value: number): string {
  const abs = Math.abs(value)
  if (abs >= 1_000_000_000) {
    return `${(value / 1_000_000_000).toFixed(1).replace(/\.0$/, '')}B`
  }
  if (abs >= 1_000_000) {
    return `${(value / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`
  }
  if (abs >= 1_000) {
    return `${(value / 1_000).toFixed(0)}k`
  }
  if (abs === 0) return '0'
  return String(Math.round(value))
}

export function formatVintage(created: string): string {
  const parts = isoParts(created)
  if (!parts || parts.month < 1 || parts.month > 12) return 'Unknown vintage'
  return `${MONTHS_SHORT[parts.month - 1]} ${parts.year}`
}

export function formatReportPeriod(periodStart: string | null, periodEnd: string | null): string {
  const start = periodStart ? isoParts(periodStart) : null
  const end = periodEnd ? isoParts(periodEnd) : null
  if (!start) return ''
  if (start.month < 1 || start.month > 12) return ''
  if (end && (end.month !== start.month || end.year !== start.year)) {
    return `${MONTHS_SHORT[start.month - 1]} ${start.year} – ${MONTHS_SHORT[end.month - 1]} ${end.year}`
  }
  return `${MONTHS_LONG[start.month - 1]} ${start.year}`
}

export function formatDate(iso: string): string {
  const parts = isoParts(iso)
  if (!parts || parts.month < 1 || parts.month > 12) return iso
  return `${parts.day} ${MONTHS_SHORT[parts.month - 1]} ${parts.year}`
}

export function formatShortDate(iso: string): string {
  const parts = isoParts(iso)
  if (!parts || parts.month < 1 || parts.month > 12) return iso
  return `${parts.day} ${MONTHS_SHORT[parts.month - 1]}`
}

export function formatTime(iso: string): string {
  const parts = isoParts(iso)
  if (!parts || parts.hour === null || parts.minute === null) return ''
  return `${String(parts.hour).padStart(2, '0')}:${String(parts.minute).padStart(2, '0')}`
}

export function formatDateTime(iso: string): string {
  const date = formatDate(iso)
  const time = formatTime(iso)
  return time ? `${date} · ${time}` : date
}

export function formatLatLng(lat: number, lng: number): string {
  const latHemisphere = lat >= 0 ? 'N' : 'S'
  const lngHemisphere = lng >= 0 ? 'E' : 'W'
  return `${Math.abs(lat).toFixed(4)}° ${latHemisphere}, ${Math.abs(lng).toFixed(4)}° ${lngHemisphere}`
}

export function movementTitle(event: CreditEvent): string {
  if (event.kind === 'issuance') {
    const period = formatReportPeriod(event.periodStart, event.periodEnd)
    return period ? `Issuance · ${period} report` : 'Issuance'
  }
  if (event.kind === 'retirement') return 'Retirement'
  if (event.counterparty) {
    return event.holdingDelta >= 0
      ? `Transfer from ${event.counterparty}`
      : `Transfer to ${event.counterparty}`
  }
  return event.holdingDelta >= 0 ? 'Transfer in' : 'Transfer out'
}

export function lineDeltaLabel(line: CreditEventLine): string {
  const parts: string[] = []
  if (line.holdingDelta !== 0) {
    parts.push(`${formatSignedCredits(line.holdingDelta)} holding`)
  }
  if (line.retiredDelta !== 0) {
    parts.push(`${formatSignedCredits(line.retiredDelta)} retired`)
  }
  return parts.join(' · ')
}
