import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import examples from '../../backend/tests/support/examples.json'
import { App } from '../src/App'
import { isMenu, isProfile, publicCode, read, type Menu, type Profile } from '../src/api'
import { periodText } from '../src/hours'
import { choices } from '../src/menu'

function example(index: number): Profile {
  const profile = examples[index]
  if (!isProfile(profile)) throw Error('Invalid example')
  return profile
}
function sampleMenu(): Menu {
  const data = structuredClone(examples[4])
  if (!isMenu(data)) throw Error('Invalid menu')
  return data
}

const [open, paused, closed, none] = [0, 1, 2, 3].map(example)
const menu = sampleMenu()
const request = vi.fn<typeof fetch>()
const code = examples[0].location!.code
const url = '/api/v1/o/' + code
const body = (data: unknown, status = 200) => Response.json(data, { status })
const error = (status: number) => body({
  error: { code: 'problem', message: 'Please wait.', request_id: 'reference-id', fields: [] },
}, status)
const button = (name: string) => screen.getByRole('button', { name })
const heading = (name: string) => screen.getByRole('heading', { name })
function sends(...urls: string[]) {
  expect(request.mock.calls.map(([path]) => path)).toEqual(urls)
}

beforeEach(() => {
  history.replaceState(null, '', '/o/' + code)
  vi.stubGlobal('fetch', request)
})
afterEach(() => {
  cleanup()
  request.mockReset()
  vi.unstubAllGlobals()
})

async function show(profile: Profile, data: Menu = menu) {
  request.mockResolvedValueOnce(body(profile)).mockResolvedValueOnce(body(data))
  render(<App/>)
  await screen.findByRole('heading', { name: profile.restaurant.name })
}

test('read returns data and distinguishes not found, backend error and no usable answer', async () => {
  request.mockResolvedValueOnce(body(menu))
  expect(await read(url, isMenu)).toEqual({ kind: 'ok', data: menu })
  for (const status of [404, 429, 500, 503]) {
    request.mockResolvedValueOnce(error(status))
    expect(await read(url, isMenu)).toEqual({
      kind: status === 404 ? 'missing' : 'failed', message: 'Please wait.', id: 'reference-id',
    })
  }
  for (const response of [new Response('invalid'), body({}), body({ categories: [null] }),
    body({error: {}}, 404), body({categories: [{...menu.categories[0], items: [{}]}]})]) {
    request.mockResolvedValueOnce(response)
    expect(await read(url, isMenu)).toEqual({ kind: 'offline' })
  }
  request.mockRejectedValueOnce(Error())
  expect(await read(url, isMenu)).toEqual({ kind: 'offline' })
  request.mockResolvedValueOnce(body({...open, location: {...open.location, time_zone: 'invalid'}}))
  expect(await read(url, isProfile)).toEqual({ kind: 'offline' })
})

test('address accepts only a decoded public code', () => {
  for (const value of ['a-b', '123', 'a'.repeat(40), code]) expect(publicCode('/o/' + value)).toBe(value)
  expect(publicCode('/o/%61bc')).toBe('abc')
  for (const value of ['', 'ab', '-abc', 'abc-', 'Aaa', 'aa_', 'a%2Fb', '%FF', '%00', 'a'.repeat(41)])
    expect(publicCode('/o/' + value)).toBeNull()
})

test.each(['/o/Bad', '/o/%FF', '/o/abc/', '/abc'])('invalid path %s sends nothing', path => {
  history.replaceState(null, '', path)
  render(<App/>)
  screen.getByRole('alert', { name: 'We could not find this restaurant.' })
  sends()
})

test.each([true, false])('pending profile sends each read once, strict mode %s', async strict => {
  request.mockReturnValueOnce(new Promise(() => {})).mockResolvedValueOnce(body(menu))
  const app = render(<App/>, { reactStrictMode: strict })
  await act(async () => app.rerender(<App/>))
  screen.getByRole('status', { name: 'Loading the menu…' })
  expect(screen.queryByRole('navigation')).toBeNull()
  sends(url, url + '/menu')
})

test('example 1 identity, contact link and all-day service', async () => {
  await show(open)
  const {location} = open
  expect(document.title).toBe(open.restaurant.name)
  screen.getByText(location.name)
  screen.getByText(location.address)
  const number = location.contact_number
  const phone = screen.getByRole('link', { name: '(' + number.slice(2,5) + ') ' + number.slice(5,8) + '-' + number.slice(8) })
  expect(phone.getAttribute('href')).toBe('tel:' + number)
  heading('Open · Taking orders')
  screen.getByText('You can browse the full menu.')
  heading("Today's hours PT")
  screen.getByText('Open 24 hours')
  fireEvent.click(button('View all hours'))
  expect(screen.getAllByText('Open 24 hours')).toHaveLength(8)
})

test('example 2 uses restaurant weekday and next opening, with distinct business and ordering hours', async () => {
  expect(window.Intl.DateTimeFormat().resolvedOptions().timeZone).not.toBe(paused.location.time_zone)
  await show(paused)
  heading('Open · Not taking orders')
  screen.getByText('Orders resume today at 5:00 PM CT.')
  heading("Today's hours CT")
  for (const text of ['11:00 AM – 2:30 PM', 'Orders until 2:00 PM', '5:00 PM – 10:00 PM', 'Orders until 9:30 PM'])
    screen.getByText(text)
  const toggle = button('View all hours')
  expect(toggle.getAttribute('aria-expanded')).toBe('false')
  fireEvent.click(toggle)
  heading('Weekly hours CT')
  expect(screen.getAllByRole('group').map(row => row.getAttribute('aria-label'))).toEqual([
    'Monday','Tuesday','Wednesday','Thursday','Friday','Saturday','Sunday',
  ])
  within(screen.getByRole('group', {name: 'Monday'})).getByText('Closed')
  const wed = screen.getByRole('group', {name: 'Wednesday'})
  expect(wed.getAttribute('aria-current')).toBe('date')
  expect(wed.textContent).toContain('(today)')
  const fri = within(screen.getByRole('group', {name: 'Friday'}))
  fri.getByText('5:00 PM – 1:00 AM next day')
  fri.getByText('Orders until 12:30 AM next day')
  fireEvent.click(toggle)
  expect(screen.queryByRole('group')).toBeNull()
})

test('example 3 closed today and next weekday in the restaurant zone', async () => {
  expect(window.Intl.DateTimeFormat().resolvedOptions().timeZone).not.toBe(closed.location.time_zone)
  await show(closed)
  heading('Closed')
  screen.getByText('Orders resume Tuesday at 5:00 PM CT.')
  screen.getByText('Closed today')
})

test('example 4 has no hours and no week', async () => {
  await show(none)
  heading('Not taking online orders')
  screen.getByText('Ordering hours are unavailable.')
  screen.getByText('No hours listed')
  expect(screen.queryByRole('button', { name: 'View all hours' })).toBeNull()
})

test('an unknown reason still allows browsing', async () => {
  await show({...none, ordering: {...none.ordering, reason: 'new_reason'}})
  heading('Not taking orders right now')
  screen.getByRole('navigation', {name:'Menu'})
})

test('hours and option counts include split starts, midnight and optional choices', () => {
  const period = {weekday:1, opens_minute:0, closes_minute:1440, ordering_starts_minute:0, ordering_stops_minute:1440}
  expect(periodText(period)).toEqual({business:'Open 24 hours', orders:null})
  expect(periodText({...period,opens_minute:720,ordering_starts_minute:780,closes_minute:1500}))
    .toEqual({business:'12:00 PM – 1:00 AM next day', orders:'Orders 1:00 PM – 12:00 AM next day'})
  expect(choices(1,1)).toBe('Choose 1')
  expect(choices(2,2)).toBe('Choose 2')
  expect(choices(1,3)).toBe('Choose 1 to 3')
  expect(choices(0,1)).toBe('Optional')
  expect(choices(0,2)).toBe('Up to 2')
})

test('example 5 category links, ordered dishes, prices, sold-out and dietary tags', async () => {
  await show(none)
  expect(screen.getAllByRole('article').map(el => within(el).getByRole('heading').textContent))
    .toEqual(menu.categories.flatMap(c => c.items.map(i => i.name)))
  for (const c of menu.categories) {
    const link = screen.getByRole('link', {name:c.name})
    expect(document.querySelector(link.getAttribute("href")!)).toBe(heading(c.name).parentElement)
    for (const item of c.items) {
      const dish = screen.getByRole('article', {name:item.name})
      expect(dish.querySelector('.price')?.textContent).toBe((item.has_sizes ? 'From ' : '') + item.price_text)
      if (item.description) within(dish).getByText(item.description)
      expect(Array.from(dish.querySelectorAll('.tags span'), tag => tag.textContent))
        .toEqual([...(item.is_sold_out ? ['Sold out'] : []), ...item.dietary_labels])
    }
  }
  screen.getByText('Dietary labels come from the restaurant. They are not allergy advice.')
})

test('example 5 disclosures, group requirements, size prices, additions and no charge', async () => {
  await show(none)
  const [first, second] = menu.categories
  const [dish, plain] = first.items
  expect(within(screen.getByRole('article', {name:plain.name})).queryByRole('button')).toBeNull()
  for (const [item,label] of [[dish,'Sizes and options'],[second.items[0],'Sizes']] as const) {
    const article = within(screen.getByRole('article',{name:item.name}))
    const toggle = article.getByRole('button',{name:label})
    expect(toggle.getAttribute('aria-expanded')).toBe('false')
    expect(article.queryByText(item.modifier_groups[0].name)).toBeNull()
    fireEvent.click(toggle)
    expect(toggle.getAttribute('aria-expanded')).toBe('true')
    item.modifier_groups.forEach((g,i) => {
      const group = article.getByRole('heading',{name:g.name}).parentElement!.parentElement!
      within(group).getByText(i === 3 ? 'Up to 2' : 'Choose 1')
      for (const option of g.options) {
        const row = within(group).getByText(option.name).parentElement!
        expect(row.textContent).toBe(option.name + (g.is_size || option.price_cents !== 0 ? option.price_text : ''))
      }
    })
  }
})

test('price text wins over deliberately different cents', async () => {
  const data = sampleMenu()
  const dish = data.categories[0].items[0]
  const [sizes, fillings] = dish.modifier_groups
  const size = sizes.options[1]
  const addition = fillings.options.find(option => option.price_cents !== 0)!
  dish.price_text = 'Server price'
  size.price_text = 'Server size price'
  addition.price_text = 'Server addition price'
  await show(open,data)
  screen.getByText('Server price')
  expect(screen.queryByText(menu.categories[0].items[0].price_text)).toBeNull()

  const article = within(screen.getByRole('article', {name:dish.name}))
  fireEvent.click(article.getByRole('button', {name:'Sizes and options'}))
  for (const option of [size, addition]) {
    const row = article.getByText(option.name).parentElement!
    expect(row.textContent).toBe(option.name + option.price_text)
  }
})

test('options without sizes use addition text and an unformatted contact stays intact', async () => {
  const data = sampleMenu()
  const dish = data.categories[0].items[0]
  dish.has_sizes = false
  dish.modifier_groups = dish.modifier_groups.filter(group => !group.is_size)
  const contact = open.location.contact_number.slice(1)
  await show({...open, location: {...open.location, contact_number: contact}}, data)
  expect(screen.getByRole('link', {name: contact}).getAttribute('href')).toBe('tel:' + contact)
  fireEvent.click(button('Options'))
  const addition = dish.modifier_groups.flatMap(g => g.options).find(o => o.price_cents !== 0)!
  screen.getByText(addition.price_text)
})

test('item names and descriptions render markup as text', async () => {
  const data = sampleMenu()
  const item = data.categories[0].items[0]
  item.name = '<em>name</em>'
  item.description = '<em>description</em>'
  await show(open,data)
  heading(item.name)
  screen.getByText(item.description)
  expect(document.querySelector('em')).toBeNull()
})

test('empty menu panel', async () => {
  await show(open,{categories:[]})
  screen.getByRole('status',{name:'The menu is not available yet.'})
})

test.each([
  [404,'We could not find this restaurant.'],
  [503,'Something went wrong.'],
  [0,"We cannot reach this restaurant's page right now."],
] as const)('profile failure %i hides menu and retries both', async (status,title) => {
  if (status) request.mockResolvedValueOnce(error(status))
  else request.mockRejectedValueOnce(Error())
  request.mockResolvedValueOnce(body(menu))
  render(<App/>)
  const alert = await screen.findByRole('alert',{name:title})
  if (status === 503) {
    within(alert).getByText('Please wait.')
    within(alert).getByText('Reference: reference-id')
  }
  expect(screen.queryByText(open.restaurant.name)).toBeNull()
  expect(screen.queryByRole('article')).toBeNull()
  sends(url,url+'/menu')
  request.mockResolvedValueOnce(body(open)).mockResolvedValueOnce(body(menu))
  fireEvent.click(button('Try again'))
  await screen.findByRole('heading',{name:open.restaurant.name})
  sends(url,url+'/menu',url,url+'/menu')
})

test.each([503,404,0])('menu failure %i keeps identity and retries only menu', async status => {
  request.mockResolvedValueOnce(body(open))
  if (status) request.mockResolvedValueOnce(error(status))
  else request.mockRejectedValueOnce(Error())
  render(<App/>)
  const alert = await screen.findByRole('alert',{name:'Menu unavailable'})
  within(alert).getByText("We couldn't load the menu. Please try again.")
  if (status) within(alert).getByText('Reference: reference-id')
  heading(open.restaurant.name)
  heading('Open · Taking orders')
  screen.getByText('Open 24 hours')
  sends(url,url+'/menu')
  request.mockResolvedValueOnce(body(menu))
  fireEvent.click(button('Try again'))
  await screen.findByRole('navigation',{name:'Menu'})
  sends(url,url+'/menu',url+'/menu')
})

test('a late menu from a failed attempt cannot replace the retry', async () => {
  let finish!: (value: Response) => void
  request.mockResolvedValueOnce(error(503)).mockReturnValueOnce(new Promise(resolve => {finish = resolve}))
  render(<App/>)
  await screen.findByRole('alert')
  request.mockResolvedValueOnce(body(open)).mockResolvedValueOnce(body(menu))
  fireEvent.click(button('Try again'))
  await screen.findByRole('navigation')
  await act(async () => finish(body({categories:[]})))
  screen.getByRole('navigation')
})
