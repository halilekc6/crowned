// Pure logic for what crowned may show. PRIVACY: everything here maps to fixed whitelists;
// nothing in this file ever sees a tool argument, a path or a prompt.

export type Category =
  | 'Writing code'
  | 'Reading code'
  | 'Running commands'
  | 'Browsing the web'
  | 'Running agents'
  | 'Planning'
  | 'Using a skill'
  | 'Using tools'

// The only strings that may ever go to the helper as `details`.
export type Details = 'Session started' | 'Thinking' | 'Waiting for you' | Category

const CATEGORIES: Record<string, Category> = {}
const add = (category: Category, tools: string[]) => {
  for (const t of tools) CATEGORIES[t] = category
}
add('Writing code', ['Edit', 'Write', 'MultiEdit', 'NotebookEdit'])
add('Reading code', ['Read', 'Glob', 'Grep', 'LS', 'NotebookRead'])
add('Running commands', ['Bash', 'PowerShell', 'BashOutput', 'KillShell', 'KillBash', 'Monitor'])
add('Browsing the web', ['WebSearch', 'WebFetch'])
add('Running agents', ['Agent', 'Task', 'SendMessage'])
add('Planning', ['TodoWrite', 'TaskCreate', 'TaskUpdate', 'TaskList', 'TaskGet', 'EnterPlanMode', 'ExitPlanMode'])
add('Using a skill', ['Skill'])

// Maps a tool NAME to a coarse category. The name is only looked up, never returned or logged.
export function toolDetails(tool: string): Category {
  return Object.hasOwn(CATEGORIES, tool) ? CATEGORIES[tool]! : 'Using tools'
}

const MODEL_RE = /(opus|sonnet|haiku|fable|mythos)[\s-]*(\d{1,2})(?:[.\-](\d{1,2}))?/i

// "claude-opus-5-5" -> "Opus 5.5". Anything unrecognised gives undefined.
export function modelLabel(raw: string): string | undefined {
  const m = MODEL_RE.exec(raw)
  if (!m) return undefined
  const family = m[1]!.charAt(0).toUpperCase() + m[1]!.slice(1).toLowerCase()
  return m[3] === undefined ? `${family} ${m[2]}` : `${family} ${m[2]}.${m[3]}`
}
