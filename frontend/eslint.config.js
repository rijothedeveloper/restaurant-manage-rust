import js from '@eslint/js'
import ts from 'typescript-eslint'

export default [
  { ignores: ['dist/**'] },
  js.configs.recommended,
  ...ts.configs.recommended,
  {
    rules: {
      'no-restricted-syntax': ['error',
        { selector: '[name="dangerouslySetInnerHTML"], [value="dangerouslySetInnerHTML"], [name="innerHTML"], [name="outerHTML"], [name="insertAdjacentHTML"]',
          message: 'Render values as text.' }
      ],
    },
  },
]
