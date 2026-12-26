// @vitest-environment node
import { ESLint } from 'eslint'
import { expect, test } from 'vitest'

// Resolve the same project configuration as linting a real TSX component.
const eslint = new ESLint()

test.each([
  ['a dangerouslySetInnerHTML attribute', 'export const render = (text: string) => <p dangerouslySetInnerHTML={{ __html: text }} />'],
  ['innerHTML assignment', 'export function render(el: HTMLElement, text: string) { el.innerHTML = text }'],
])('rejects %s with the markup rule', async (_, source) => {
  const [result] = await eslint.lintText(source, { filePath: 'src/Example.tsx' })
  expect(result.messages).toEqual([
    expect.objectContaining({ ruleId: 'no-restricted-syntax', severity: 2 }),
  ])
})

test('allows rendering text in JSX', async () => {
  const [result] = await eslint.lintText('export const render = (text: string) => <p>{text}</p>', {
    filePath: 'src/Example.tsx',
  })
  expect(result.messages).toEqual([])
})
