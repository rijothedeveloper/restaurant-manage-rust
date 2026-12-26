import { useState } from 'react'
import type { Period, Profile } from './api'

const week = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']

function time(minute: number) {
  const hour = Math.floor(minute / 60) % 24
  return (hour % 12 || 12) + ':' + String(minute % 60).padStart(2, '0')
    + (hour < 12 ? ' AM' : ' PM') + (minute >= 1440 ? ' next day' : '')
}

export function periodText(p: Period) {
  const { opens_minute: open, closes_minute: close, ordering_starts_minute: start,
    ordering_stops_minute: stop } = p
  const business = open === 0 && close === 1440 ? 'Open 24 hours' : time(open) + ' – ' + time(close)
  const orders = start !== open ? 'Orders ' + time(start) + ' – ' + time(stop)
    : stop !== close ? 'Orders until ' + time(stop) : null
  return { business, orders }
}

function Periods({ periods }: { periods: Period[] }) {
  return periods.map(p => {
    const { business, orders } = periodText(p)
    return <div className="period" key={p.opens_minute}>
      <strong>{business}</strong>{orders && <span>{orders}</span>}
    </div>
  })
}

function local(instant: string, timeZone: string) {
  const date = new Date(instant)
  const parts = new Intl.DateTimeFormat('en-US', {
    timeZone, weekday: 'long', timeZoneName: 'shortGeneric',
  }).formatToParts(date)
  return {
    day: parts.find(p => p.type === 'weekday')!.value,
    zone: parts.find(p => p.type === 'timeZoneName')!.value,
    date: date.toLocaleDateString('en-US', { timeZone }),
    clock: date.toLocaleTimeString('en-US', { timeZone, hour: 'numeric', minute: '2-digit' }),
  }
}

function availability(profile: Profile, today: string) {
  const { is_available, reason, next_opening_at } = profile.ordering
  if (is_available) return ['open', 'Open · Taking orders', 'You can browse the full menu.']
  if (reason === 'no_hours') return ['closed', 'Not taking online orders', 'Ordering hours are unavailable.']
  if (reason === 'outside_hours' && next_opening_at) {
    const next = local(next_opening_at, profile.location.time_zone)
    const when = next.date === today ? 'today' : next.day
    const sentence = `Orders resume ${when} at ${next.clock} ${next.zone}.`
    return profile.is_business_open ? ['paused', 'Open · Not taking orders', sentence]
      : ['closed', 'Closed', sentence]
  }
  return ['closed', 'Not taking orders right now']
}

export function Hours({ profile }: { profile: Profile }) {
  const [expanded, setExpanded] = useState(false)
  const today = local(profile.as_of, profile.location.time_zone)
  const [state, heading, sentence] = availability(profile, today.date)
  const days = week.map((day, index) => ({
    day, periods: profile.hours.filter(p => p.weekday === index + 1),
  }))
  const periods = days.find(d => d.day === today.day)!.periods
  return <>
    <section className={'availability ' + state}>
      <h2>{heading}</h2>
      {sentence && <p>{sentence}</p>}
    </section>
    <section className="hours" aria-labelledby="today">
      <h2 id="today">Today's hours <small>{today.zone}</small></h2>
      <div className="periods">{periods.length ? <Periods periods={periods}/>
        : profile.hours.length ? 'Closed today' : 'No hours listed'}</div>
      {profile.hours.length > 0 && <>
        <button aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>View all hours</button>
        {expanded && <div className="week">
          <h3>Weekly hours <small>{today.zone}</small></h3>
          {days.map(({day, periods}) => <div key={day} role="group" aria-label={day}
            className="day" aria-current={day === today.day ? 'date' : undefined}>
            <span><abbr title={day}>{day.slice(0,3)}</abbr>{day === today.day && ' (today)'}</span>
            <div>{periods.length ? <Periods periods={periods}/> : 'Closed'}</div>
          </div>)}
        </div>}
      </>}
    </section>
  </>
}
