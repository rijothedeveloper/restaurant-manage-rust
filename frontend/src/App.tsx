import { useEffect, useRef, useState } from 'react'
import { isMenu, isProfile, publicCode, read, type Menu, type Profile, type Result } from './api'
import { Hours } from './hours'
import { Categories, Dishes } from './menu'

function Identity({ restaurant, location }: Profile) {
  const phone = location.contact_number.replace(/^\+1(\d{3})(\d{3})(\d{4})$/, '($1) $2-$3')
  return <header><div className="wrap">
    <div className="location">{location.name}</div>
    <h1>{restaurant.name}</h1>
    <div className="contact">
      <span><svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M20 10c0 5-8 12-8 12S4 15 4 10a8 8 0 0 1 16 0Z"/><circle cx="12" cy="10" r="2.5"/>
      </svg>{location.address}</span>
      <a href={'tel:' + location.contact_number}><svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 3h4l2 5-3 2c1 3 4 6 7 7l2-3 5 2v4c0 1-1 2-3 2C10 21 3 14 2 6q0-3 2-3Z"/>
      </svg>{phone}</a>
    </div>
  </div></header>
}

interface PanelProps {
  title: string
  message?: string
  reference?: string
  retry?: () => void
  status?: boolean
  nested?: boolean
}

function Panel({title, message, reference, retry, status, nested}: PanelProps) {
  const Heading = nested ? 'h2' : 'h1'
  return <section className="panel" role={status ? 'status' : 'alert'} aria-label={title}>
    <Heading>{title}</Heading>
    {message && <p>{message}</p>}
    {reference && <p>Reference: {reference}</p>}
    {retry && <button onClick={retry}><svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 10a8 8 0 1 1 1 7M4 4v6h6"/>
    </svg>Try again</button>}
  </section>
}

export function Offline({ retry }: { retry: () => void }) {
  return <Panel title="We cannot reach this restaurant's page right now."
    message="Check your connection and try again." retry={retry}/>
}

export function App({ origin = '' }: { origin?: string }) {
  const code = publicCode(window.location.pathname)
  const url = origin + '/api/v1/o/' + code
  const [profile, setProfile] = useState<Result<Profile>>()
  const [menu, setMenu] = useState<Result<Menu>>()
  const attempt = useRef(0)

  function loadMenu() {
    const generation = ++attempt.current
    setMenu(undefined)
    void read(url + '/menu', isMenu).then(answer => {
      // A slow C2 from a previous attempt must not overwrite a retry.
      if (generation === attempt.current) setMenu(answer)
    })
  }

  function load() {
    setProfile(undefined)
    void read(url, isProfile).then(setProfile)
    loadMenu()
  }

  useEffect(() => {
    if (code && attempt.current === 0) load()
  }, [code])

  const name = profile?.kind === 'ok' ? profile.data.restaurant.name : 'Menu'
  useEffect(() => { document.title = name }, [name])

  if (!code || profile?.kind === 'missing') return <Panel title="We could not find this restaurant."
    message="Check the address and try again." retry={code ? load : undefined}/>
  if (!profile) return <Panel status title="Loading the menu…"/>
  if (profile.kind === 'offline') return <Offline retry={load}/>
  if (profile.kind !== 'ok') return <Panel title="Something went wrong."
    message={profile.message} reference={profile.id} retry={load}/>

  const categories = menu?.kind === 'ok' ? menu.data.categories : []
  return <>
    <Identity {...profile.data}/>
    <main className="wrap">
      <div className="sidebar">
        <Hours profile={profile.data}/>
        {categories.length > 0 && <Categories categories={categories}/>}
      </div>
      {!menu ? <Panel nested status title="Loading the menu…"/>
        : menu.kind !== 'ok' ? <Panel nested title="Menu unavailable"
          message="We couldn't load the menu. Please try again."
          reference={menu.kind === 'offline' ? undefined : menu.id} retry={loadMenu}/>
        : categories.length === 0 ? <Panel nested status title="The menu is not available yet."/>
        : <Dishes categories={categories}/>}
    </main>
  </>
}
