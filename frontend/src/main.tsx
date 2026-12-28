import { createRoot } from 'react-dom/client'
import { apiOrigin } from './api'
import { App, Offline } from './App'
import './style.css'

const root = createRoot(document.getElementById('root')!)

async function start() {
  let origin = null
  try {
    const response = await fetch('/assets/config.json')
    if (response.ok) origin = apiOrigin(await response.json())
  } catch {
    // A missing or unreadable configuration must never fall back to another API.
  }
  root.render(origin === null ? <Offline retry={start}/> : <App origin={origin}/>)
}

void start()
