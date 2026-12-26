import { useEffect, useState } from 'react'
import type { Group, Item, Menu } from './api'

export function choices(min: number, max: number) {
  if (!min) return max === 1 ? 'Optional' : 'Up to ' + max
  return min === max ? 'Choose ' + min : `Choose ${min} to ${max}`
}

function Options({ group }: { group: Group }) {
  return <section className="group">
    <div className="row"><h4>{group.name}</h4>
      <span>{choices(group.min_options, group.max_options)}</span></div>
    {group.options.map(o => <div className="row" key={o.id}>
      <span>{o.name}</span>
      {(group.is_size || o.price_cents !== 0) && <span>{o.price_text}</span>}
    </div>)}
  </section>
}

function Dish({ item }: { item: Item }) {
  const [expanded, setExpanded] = useState(false)
  const groups = item.modifier_groups
  const label = !item.has_sizes ? 'Options' : groups.length > 1 ? 'Sizes and options' : 'Sizes'
  return <article aria-labelledby={item.id}>
    <div className={'row dish' + (item.is_sold_out ? ' sold' : '')}>
      <h3 id={item.id}>{item.name}</h3>
      <span className="price">{item.has_sizes && <span>From </span>}{item.price_text}</span>
    </div>
    {item.description && <p>{item.description}</p>}
    {(item.is_sold_out || item.dietary_labels.length > 0) && <div className="tags">
      {item.is_sold_out && <span className="sold-tag">Sold out</span>}
      {item.dietary_labels.map((label, index) => <span key={index}>{label}</span>)}
    </div>}
    {groups.length > 0 && <button aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>{label}</button>}
    {expanded && groups.map(g => <Options key={g.id} group={g}/>)}
  </article>
}

export function Categories({ categories }: Menu) {
  const [current, setCurrent] = useState(categories[0].id)
  useEffect(() => {
    function track() {
      let visible = categories[0].id
      for (const category of categories) {
        const top = document.getElementById('category-' + category.id)!.getBoundingClientRect().top
        if (top <= 100) visible = category.id
      }
      if (window.scrollY > 0 && window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 1)
        visible = categories[categories.length - 1].id
      setCurrent(visible)
    }
    track()
    window.addEventListener('scroll', track)
    return () => window.removeEventListener('scroll', track)
  }, [categories])
  return <nav aria-label="Menu">
    <h2>Menu</h2>
    {categories.map(c => <a key={c.id} href={'#category-' + c.id}
      aria-current={current === c.id ? 'location' : undefined}>{c.name}</a>)}
  </nav>
}

export function Dishes({ categories }: Menu) {
  return <div className="menu">
    {categories.map(c => <section key={c.id} id={'category-' + c.id} tabIndex={-1}>
      <h2>{c.name}</h2>
      {c.items.map(item => <Dish key={item.id} item={item}/>)}
    </section>)}
    <p className="note"><svg viewBox="0 0 24 24" aria-hidden="true">
      <circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10v1"/>
    </svg>Dietary labels come from the restaurant. They are not allergy advice.</p>
  </div>
}
