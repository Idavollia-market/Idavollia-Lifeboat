/** 救生艇与船员手记。各页面独立接收当前视角投影、保存输入并向宿主提交动作。 */
const byId = (id) => document.getElementById(id)
const root = document.querySelector('main')
const boatPanel = root.dataset.panel === 'boat'
const phases = { setup: '准备出航', supply: '挑选补给', action: '船员行动', row: '划船', demand: '回应要求',
  object: '阻止行动', fight: '争斗', helm: '掌舵', overboard: '落水', thirst: '口渴', share_drink: '同饮',
  trade_pick: '提出交易', trade_offer: '选择回礼', trade_confirm: '确认交易', over: '靠岸' }
let view
let readOnly = true
let pending = null
let serial = 0
let selected = ''
let formValues = {}
let synchronized = ''

function element(tag, content, cls) {
  const node = document.createElement(tag)
  if (content !== undefined) node.textContent = content
  if (cls) node.className = cls
  return node
}
function image(asset, alt, cls) {
  const img = element('img', undefined, cls)
  img.src = './assets/' + encodeURIComponent(asset) + '.webp'
  img.alt = alt || ''
  return img
}
function button(label, run, cls) {
  const node = element('button', label, cls)
  node.type = 'button'
  node.addEventListener('click', run)
  return node
}
function reveal(cards) {
  byId('detail-body').replaceChildren(...cards.map(({ asset_id, alt, detail }) => {
    const figure = element('figure')
    if (asset_id) figure.append(image(asset_id, alt))
    figure.append(element('figcaption', [alt, detail].filter(Boolean).join(' · ')))
    return figure
  }))
  if (!byId('detail').open) byId('detail').showModal()
}
/** 标准组件既能通栏显示，也能放在舞台行里。 */
function projectedDirective(kind) {
  return view.ui_directives.flatMap((d) => d.component === 'row' ? d.children : [d])
    .find((d) => d.component === kind)
}
function allowed(kind) {
  return !readOnly && view.allowed_actions.find((a) => a.action_type === kind)
}
function submit(kind, payload) {
  if (!allowed(kind) || pending) return
  pending = root.dataset.panel + '-' + ++serial
  byId('error').hidden = true
  parent.postMessage({ type: 'action_submit', request_id: pending, action_type: kind,
    payload, expected_phase_seq: view.phase_seq }, '*')
  renderControls()
}
function choose(kind, values = {}) {
  const action = allowed(kind)
  if (!action || pending) return
  if (!Object.keys(action.payload_schema.properties).length) {
    submit(kind, {})
    return
  }
  selected = kind
  formValues = { ...values }
  renderControls()
}
function renderControls() {
  const bar = byId('commands')
  bar.replaceChildren()
  const actions = readOnly ? [] : view.allowed_actions
  for (const action of actions) {
    const btn = button(action.label, () => choose(action.action_type))
    btn.setAttribute('aria-pressed', String(action.action_type === selected))
    btn.disabled = !!pending
    bar.append(btn)
  }
  const action = allowed(selected)
  const form = byId('decision')
  form.hidden = !action
  const fields = byId('fields')
  fields.replaceChildren()
  if (!action) return
  for (const [key, schema] of Object.entries(action.payload_schema.properties)) {
    const label = element('label', schema.title)
    const select = element('select')
    const choices = schema.oneOf || (schema.enum || []).map((v) => ({ const: v, title: String(v) }))
    for (const [i, choice] of choices.entries()) {
      const option = element('option', choice.title)
      option.value = String(i)
      select.append(option)
    }
    const old = choices.findIndex((o) => o.const === formValues[key])
    select.selectedIndex = Math.max(0, old)
    formValues[key] = choices[select.selectedIndex]?.const
    select.disabled = !!pending
    select.addEventListener('change', () => { formValues[key] = choices[select.selectedIndex].const })
    label.append(select)
    fields.append(label)
  }
  form.querySelector('button').disabled = !!pending
  form.querySelector('button').textContent = selected === 'embark' ? '出航' : '确认' + action.label
}
function renderBoat(table, state) {
  const crew = byId('crew')
  crew.replaceChildren()
  byId('boat').hidden = !state.crew
  if (!state.crew) return
  crew.classList.toggle('roomy', state.bow_to_stern.length <= 5)
  for (const [index, id] of state.bow_to_stern.entries()) {
    const seat = table.seats.find((p) => p.actor_id === id)
    const entry = state.crew.find((p) => p.actor_id === id)
    const player = view.players.find((p) => p.actor_id === id)
    const node = element('article', undefined, 'seat')
    node.classList.toggle('active', view.active_speaker_id === id)
    node.classList.toggle('out', seat.dimmed)
    const [role, ...gear] = seat.shown
    const head = button('', () => reveal([role]), 'role')
    head.setAttribute('aria-label', role.alt + '的角色能力')
    head.append(image(role.asset_id, role.alt, 'portrait'))
    const inside = element('div', undefined, 'inner')
    inside.append(element('strong', entry.role), element('small', player.display_name + (id === view.viewer_id ? ' · 你' : '')),
      element('small', entry.status + ' · 伤 ' + entry.wounds + '/' + entry.size, 'wounds'),
      element('small', '力量 ' + entry.strength + ' · 手牌 ' + entry.hand_count))
    const flags = seat.badges.map((b) => b.label).filter((v) => v !== entry.status)
    if (entry.rowed) flags.push('已划船')
    if (entry.fought) flags.push('已争斗')
    if (flags.length && view.phase !== 'over') inside.append(element('small', flags.join(' · ')))
    if (gear.length) {
      const list = element('div', undefined, 'gear')
      for (const card of gear) list.append(button(card.alt, () => reveal([card])))
      inside.append(list)
    }
    node.setAttribute('aria-label', '船位 ' + (index + 1) + '，' + entry.role)
    node.append(head, inside)
    crew.append(node)
  }
}
function renderSea(table) {
  const strip = byId('sea')
  strip.replaceChildren()
  const piles = table.zones.filter((z) => z.slot === 'pile')
  const sea = table.zones.find((z) => z.id === 'sea')
  for (const z of piles) {
    const block = element('span', undefined, 'sea-piece')
    if (z.cards[0]) block.append(image(z.cards[0].asset_id, ''))
    block.append(element('span', z.label + ' ' + z.count))
    strip.append(block)
  }
  for (const card of sea?.cards || []) {
    const block = button('', () => reveal([card]), 'sea-piece')
    block.append(image(card.asset_id, ''), element('span', card.alt))
    strip.append(block)
  }
  strip.hidden = !strip.childElementCount
}
function renderCards(table) {
  const cards = byId('cards')
  cards.replaceChildren()
  const zones = table.zones.filter((z) => z.slot === 'choices' || z.slot === 'hand')
  zones.sort((a, b) => Number(a.slot === 'hand') - Number(b.slot === 'hand'))
  for (const z of zones) {
    const line = element('div', undefined, 'card-list')
    for (const [index, card] of z.cards.entries()) {
      const run = () => {
        const binding = card.pick
        if (z.slot === 'choices' && binding && allowed(binding.action_type)) {
          const variant = view.phase === 'row' && selected === 'return_course' ? selected : binding.action_type
          choose(variant, { [binding.field]: binding.value })
        } else reveal([card])
      }
      const btn = button('', run, 'face')
      btn.append(image(card.asset_id, card.alt), element('span',
        z.id === 'courses' ? '航线 ' + (index + 1) : card.alt))
      btn.title = card.detail || card.alt
      line.append(btn)
    }
    const group = element('div', undefined, 'card-group')
    group.append(element('h2', z.label), line)
    cards.append(group)
  }
}
function renderResults(state) {
  byId('results').hidden = view.phase !== 'over'
  if (view.phase !== 'over') return
  const table = element('table')
  const header = element('tr')
  for (const col of ['角色', '结局', '生存', '财宝', '爱恋', '憎恨', '总分']) header.append(element('th', col))
  const thead = element('thead')
  thead.append(header)
  const tbody = element('tbody')
  const ranked = [...state.crew].sort((a, b) => b.settlement.total - a.settlement.total)
  for (const p of ranked) {
    const s = p.settlement
    const row = element('tr')
    const player = view.players.find((v) => v.actor_id === p.actor_id)
    for (const val of [p.role + ' · ' + player.display_name, p.status, s.survival, s.treasure,
      s.love + ' +' + s.love_score, s.hate + ' +' + s.hate_score, s.total]) row.append(element('td', val))
    tbody.append(row)
  }
  table.append(thead, tbody)
  byId('ledger').replaceChildren(table)
}
function renderBoatPanel(table, state) {
  const setup = view.phase === 'setup'
  byId('subtitle').textContent = setup ? view.players.length + ' 位船员 · 准备出航'
    : '漂流第 ' + view.round_num + ' 天 · ' + state.edition
  byId('gulls').replaceChildren()
  if (!setup) {
    for (let i = 0; i < 4; i++) byId('gulls').append(image('token-bird', '', i >= state.gulls ? 'unseen' : ''))
    byId('gulls').setAttribute('aria-label', '已发现 ' + state.gulls + ' 只海鸥')
  }
  byId('setup').hidden = !setup
  if (setup) {
    byId('instruction').textContent = state.summary
    renderControls()
  }
  renderBoat(table, state)
  renderSea(table)
  renderResults(state)
}
function renderLogbook(table, state) {
  byId('phase').textContent = phases[view.phase] || '船员手记'
  byId('instruction').textContent = state.summary
  byId('last').textContent = view.phase !== 'over' ? state.last_event : ''
  const secrets = projectedDirective('secret_drawer')
  byId('secret').hidden = !secrets?.entries?.length
  byId('secret').onclick = () => reveal(secrets.entries.map((s) => ({ asset_id: s.asset_id, alt: s.label, detail: s.content })))
  const trade = view.private_state
  const offer = [trade.offer && ('出价：' + trade.offer.name + ' · ' + trade.offer.effect),
    trade.counter && ('回礼：' + trade.counter.name + ' · ' + trade.counter.effect)].filter(Boolean)
  byId('exchange').hidden = !offer.length
  byId('exchange').textContent = offer.join(' · ')
  renderControls()
  renderCards(table)
}
byId('commit').addEventListener('click', () => {
  submit(selected, { ...formValues })
})
byId('close').addEventListener('click', () => byId('detail').close())
window.addEventListener('message', ({ source, data }) => {
  if (source !== parent || !data) return
  if (data.type === 'view_sync') {
    view = data.view
    readOnly = data.read_only !== false
    const revision = JSON.stringify([view.room_id, view.viewer_id, view.phase_seq, readOnly])
    if (revision !== synchronized) {
      synchronized = revision
      selected = ''
      formValues = {}
      pending = null
      byId('error').hidden = true
      if (byId('detail').open) byId('detail').close()
      byId('detail-body').replaceChildren()
    }
    const table = projectedDirective('table_scene')
    if (boatPanel) renderBoatPanel(table, view.public_state)
    else renderLogbook(table, view.public_state)
  } else if (data.type === 'action_result' && pending && data.request_id === pending) {
    pending = null
    byId('error').hidden = data.ok !== false
    byId('error').textContent = data.error || '操作未生效，请按最新牌桌重新选择。'
    renderControls()
  }
})
if (typeof ResizeObserver === 'function') {
  new ResizeObserver(() => parent.postMessage({ type: 'resize', height: Math.ceil(root.getBoundingClientRect().height) }, '*')).observe(root)
}
parent.postMessage({ type: 'ready' }, '*')
