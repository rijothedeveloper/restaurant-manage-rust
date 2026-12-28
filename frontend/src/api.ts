export function apiOrigin(value: unknown): string | null {
  if (value === 'self') return ''
  if (typeof value !== 'string') return null
  try {
    const url = new URL(value)
    // Comparing the serialized origin also rejects credentials and normalized spellings.
    if (url.origin !== value) return null
    return url.protocol === 'https:' || (url.protocol === 'http:' && url.hostname === '127.0.0.1')
      ? value : null
  } catch {
    return null
  }
}

export interface Period {
  weekday: number
  opens_minute: number
  closes_minute: number
  ordering_starts_minute: number
  ordering_stops_minute: number
}

export interface Profile {
  restaurant: { name: string }
  location: { name: string, address: string, contact_number: string, time_zone: string }
  hours: Period[]
  is_business_open: boolean
  ordering: { is_available: boolean, reason: string | null, next_opening_at: string | null }
  as_of: string
}

interface Named { id: string, name: string }
export interface Group extends Named {
  is_size: boolean
  min_options: number
  max_options: number
  options: (Named & { price_cents: number, price_text: string })[]
}
export interface Item extends Named {
  description: string
  price_text: string
  has_sizes: boolean
  is_sold_out: boolean
  dietary_labels: string[]
  modifier_groups: Group[]
}
export interface Menu { categories: (Named & { items: Item[] })[] }

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function named(value: unknown): value is Record<string, unknown> & Named {
  return record(value) && typeof value.id === 'string' && typeof value.name === 'string'
}

function list(value: unknown, valid: (entry: unknown) => boolean) {
  return Array.isArray(value) && value.every(valid)
}

function instant(value: unknown) {
  return typeof value === 'string' && Number.isFinite(Date.parse(value))
}

// Validate the fields we render before publishing either response to React.
export function isProfile(data: unknown): data is Profile {
  if (!record(data)) return false
  const { restaurant, location, ordering, hours } = data
  if (!(record(restaurant) && typeof restaurant.name === 'string'
    && record(location) && typeof location.name === 'string'
    && typeof location.address === 'string' && typeof location.contact_number === 'string'
    && typeof location.time_zone === 'string' && instant(data.as_of)
    && typeof data.is_business_open === 'boolean'
    && record(ordering) && typeof ordering.is_available === 'boolean'
    && (ordering.reason === null || typeof ordering.reason === 'string')
    && (instant(ordering.next_opening_at)
      || (ordering.reason !== 'outside_hours' && ordering.next_opening_at === null))
    && list(hours, p => record(p) && Number.isInteger(p.weekday)
      && Number.isInteger(p.opens_minute) && Number.isInteger(p.closes_minute)
      && Number.isInteger(p.ordering_starts_minute) && Number.isInteger(p.ordering_stops_minute)))) return false
  // Invalid zones throw here, inside read's error boundary.
  new Intl.DateTimeFormat('en-US', { timeZone: location.time_zone })
  return true
}

function group(g: unknown) {
  return named(g) && typeof g.is_size === 'boolean'
    && Number.isInteger(g.min_options) && Number.isInteger(g.max_options)
    && list(g.options, o => named(o) && typeof o.price_text === 'string'
      && Number.isInteger(o.price_cents))
}

function item(i: unknown) {
  return named(i) && typeof i.description === 'string'
    && typeof i.price_text === 'string' && typeof i.has_sizes === 'boolean'
    && typeof i.is_sold_out === 'boolean' && list(i.dietary_labels, l => typeof l === 'string')
    && list(i.modifier_groups, group)
}

export function isMenu(data: unknown): data is Menu {
  return record(data) && list(data.categories, c => named(c) && list(c.items, item))
}

export type Result<T> =
  | { kind: 'ok', data: T }
  | { kind: 'missing' | 'failed', message: string, id: string }
  | { kind: 'offline' }

export async function read<T>(url: string, valid: (value: unknown) => value is T): Promise<Result<T>> {
  try {
    const response = await fetch(url)
    const data: unknown = await response.json()
    if (response.ok && valid(data)) return { kind: 'ok', data }
    if (!response.ok && record(data) && record(data.error)) {
      const { code, message, request_id, fields } = data.error
      if (typeof code === 'string' && typeof message === 'string'
        && typeof request_id === 'string' && Array.isArray(fields)) {
        return { kind: response.status === 404 ? 'missing' : 'failed', message, id: request_id }
      }
    }
  } catch {
    // Network errors, invalid JSON and unsupported time zones have no usable answer.
  }
  return { kind: 'offline' }
}

export function publicCode(path: string) {
  if (!path.startsWith('/o/')) return null
  try {
    const code = decodeURIComponent(path.slice(3))
    return /^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$/.test(code) ? code : null
  } catch {
    return null
  }
}
