/** 救生艇整桌视图。只使用宿主发来的本席投影；所有行动均由宿主浮条确认。 */
const byId = id => document.getElementById(id)
const root = document.querySelector('main')
const sceneEl = document.querySelector('.scene')
const dialog = byId('detail')
const body = byId('detail-body')
const secret = byId('secret')
const ceremonyEl = byId('ceremony')
const ceremonyStep = byId('ceremony-step')
const ceremonySub = byId('ceremony-sub')
const ceremonySpread = byId('ceremony-spread')
const ceremonyRelations = byId('ceremony-relations')
const ceremonyFoot = byId('ceremony-foot')
const phases = { supply: '挑选补给', action: '船员行动', row: '划船', demand: '回应要求',
  object: '阻止行动', fight: '争斗', helm: '掌舵', overboard: '落水', thirst: '口渴', share_drink: '同饮',
  trade_pick: '提出交易', trade_offer: '选择回礼', trade_confirm: '确认交易', over: '靠岸' }
const portraits = ['lauren', 'captain', 'madame-wong', 'kid', 'first-mate', 'frenchy', 'stephen', 'doctor']
const supplies = ['water', 'painting', 'jewels', 'cash', 'cannibalism', 'chum', 'medkit', 'rum',
  'hook', 'blackjack', 'compass', 'preserver', 'knife', 'parasol', 'flare', 'oar']
const ROLE_INFO = {
  '罗伦小姐': { key: 'lauren', ability: '珠宝得分翻倍。' },
  '史蒂芬先生': { key: 'stephen', ability: '名画得分翻倍。' },
  '船长': { key: 'captain', ability: '现金得分翻倍。' },
  '大副': { key: 'first-mate', ability: '体型为 8，在争斗中占优势。' },
  '黄夫人': { key: 'madame-wong', ability: '别人使用水壶或借酒壮胆时，你也可以获得同一效果。' },
  '法国佬': { key: 'frenchy', ability: '落水时免受普通落水伤害，鲨鱼仍会造成伤害。' },
  '哈特医生': { key: 'doctor', ability: '你使用医疗包后可以保留它。' },
  '小孩': { key: 'kid', ability: '随机偷取一张手牌时，对方不能拒绝。' },
}
const ITEM_INFO = [
  ['water', '水', '航行时，替任一角色抵消一次口渴。用后弃置。'],
  ['painting-2', '名画', '终局时值 2 分。'],
  ['painting-3a', '名画', '终局时值 3 分。'],
  ['painting-3b', '名画', '终局时值 3 分。'],
  ['jewels', '珠宝', '持有一、二、三张珠宝，分别得 1、4、8 分。'],
  ['cash', '大把钞票', '终局时值 1 分。'],
  ['cannibalism', '人吃人', '特殊行动。选择船上一具尸体供大家充饥，每位生还者减 1 伤。其他清醒者可以发起争斗阻止。'],
  ['chum', '一桶诱饵', '航行时引来鲨鱼，所有落水者额外受 1 伤。用后弃置。'],
  ['medkit', '医疗箱', '特殊行动。让任一生还者减 1 伤。用后弃置，哈特医生可以保留。'],
  ['rum', '借酒壮胆', '每人每天限喝一次。亮出并保留本牌，本日争斗力量加 3，并额外口渴一次。'],
  ['hook', '鱼钩', '争斗时增加 4 点力量。'],
  ['blackjack', '一记闷棍', '争斗时增加 2 点力量。'],
  ['compass', '指南针', '你掌舵时，可以多抽一张航行牌加入候选，再选择航线。'],
  ['preserver', '救生圈', '可交给清醒角色。持有者免受普通落水伤害，昏迷后仍受保护。'],
  ['knife', '短刀', '争斗时增加 3 点力量。'],
  ['parasol', '阳伞', '特殊行动。撑开后，每日可免受一次口渴伤害。转让或被夺时保持撑开，落水时弃置。'],
  ['flare', '信号枪', '在争斗中弃置，本次力量加 8。也可用特殊行动翻三张航行牌，只结算海鸥，再将牌放回牌库底并弃枪。'],
  ['oar', '船桨', '争斗力量加 1。划船时可以多看一张航行牌。'],
]
const WEATHER_INFO = [
  ['巨浪', '航行牌出现争斗标记时，参与争斗者改为落水，免去该标记带来的口渴。'],
  ['闷热', '每次口渴需要两份水才能抵消。'],
  ['风平浪静', '跳过今天的航行阶段。'],
  ['炎热', '今天每位角色额外口渴一次。'],
  ['晴空', '将已弃的天气牌洗回天气牌库。今天没有其他天气效果。'],
  ['浓雾', '忽略今天出现的所有海鸥符号。'],
  ['暴风雨', '航行牌出现划船标记时，划船者改为落水，免去该标记带来的口渴。'],
  ['狂风', '正常航行前，先翻开牌库顶一张航行牌，执行它的全部效果。'],
  ['雨天', '忽略今天所有来源的口渴。'],
  ['礼拜天', '立即额外进行一次补给。'],
]
const numerals = ['Ⅰ', 'Ⅱ', 'Ⅲ', 'Ⅳ', 'Ⅴ', 'Ⅵ', 'Ⅶ', 'Ⅷ']
const poolSizes = { '基础版': 6, '哈特医生': 7, '黄夫人': 7, '双角色扩展': 8 }
const seenCeremony = new Set()
let view, revision, zoneId
let readOnly = true
let motion = !matchMedia('(prefers-reduced-motion: reduce)').matches
let ceremonyActive = false
let ceremonyToken = 0
let ceremonyCancel = null
const ceremonyTimers = new Set()
const draft = window.connectDraft((state, message) => {
  byId('error').hidden = !message
  byId('error').textContent = message
  renderControls()
  highlightDraft()
  for (const btn of body.querySelectorAll('.action')) btn.disabled = draft.busy
})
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

function tile(index, rows) {
  const node = element('i', undefined, rows === 2 ? 'portrait' : 'tile')
  node.style.backgroundPosition = (index % 4 * 100 / 3) + '% ' + (Math.floor(index / 4) * 100 / (rows - 1)) + '%'
  return node
}

function openDetail(title, ...children) {
  hideSecrets()
  byId('title').textContent = title
  body.replaceChildren(...children)
  if (!dialog.open) dialog.showModal()
  dialog.scrollTop = 0
  byId('close').focus({ preventScroll: true })
}
byId('close').onclick = () => dialog.close()
dialog.addEventListener('click', event => {
  const r = dialog.getBoundingClientRect()
  if (event.target === dialog && (event.clientX < r.left || event.clientX > r.right ||
    event.clientY < r.top || event.clientY > r.bottom)) dialog.close()
})
dialog.addEventListener('close', () => {
  if (!dialog.open) body.replaceChildren()
})
byId('journal').onclick = () => {
  const state = view.public_state
  const list = element('ol', undefined, 'log')
  const events = state.ship_log?.length ? state.ship_log : [[view.round_num, state.last_event]]
  for (const [day, message] of [...events].reverse()) {
    const line = element('li')
    line.append(element('strong', '第 ' + day + ' 天'), element('span', message))
    list.append(line)
  }
  openDetail('航海日志', element('p', state.edition + ' · 最近的公开事件'), list)
}
byId('settings').onclick = () => {
  const stack = element('div', undefined, 'settings-stack')
  const label = element('label', '启用天气、换座、摸牌与抽角动效')
  const check = element('input')
  check.type = 'checkbox'
  check.checked = motion
  check.onchange = () => {
    motion = check.checked
    root.classList.toggle('motion', motion)
  }
  label.prepend(check)
  stack.append(label)
  if (view && view.public_state?.crew && view.phase !== 'over') {
    stack.append(button('重播开局抽角仪式', () => {
      dialog.close()
      void startCeremony({ replay: true })
    }, 'action'))
  }
  openDetail('画面设置', stack)
}

function actions() {
  return readOnly ? [] : view.allowed_actions
}
function actionButton(action, preset = {}) {
  const label = { show: '公开物品', stand_by: '等待回合' }[action.action_type] || action.label
  const btn = button(label, () => choose(action, preset), 'action')
  btn.title = action.label
  btn.disabled = draft.busy
  btn.setAttribute('aria-pressed', String(draft.state.action_type === action.action_type))
  return btn
}
function choose(action, preset) {
  if (draft.busy || !actions().some(a => a.action_type === action.action_type)) return
  const payload = { ...preset }
  const fields = Object.entries(action.payload_schema.properties)
  function complete() {
    if (!fields.every(([key]) => Object.hasOwn(payload, key))) return false
    if (draft.update(action.action_type, payload)) dialog.close()
    return true
  }
  const form = element('div', undefined, 'form')
  for (const [key, schema] of fields) {
    // 从角色或牌面进入时沿用点选对象，只有多个候选的字段才需要玩家选择。
    const choices = schema.oneOf || schema.enum.map(value => ({ const: value, title: String(value) }))
    if (choices.length === 1) payload[key] = choices[0].const
    if (Object.hasOwn(payload, key)) {
      const selected = choices.find(c => c.const === payload[key])
      form.append(element('p', schema.title + ' · ' + selected.title))
      continue
    }
    const group = element('div', undefined, 'options')
    group.setAttribute('role', 'group')
    group.setAttribute('aria-label', schema.title)
    for (const option of choices) {
      const pick = button(option.title, () => {
        payload[key] = option.const
        for (const btn of group.children) btn.setAttribute('aria-pressed', String(btn === pick))
        complete()
      }, 'action')
      pick.setAttribute('aria-pressed', 'false')
      group.append(pick)
    }
    const section = element('section', schema.title)
    section.append(group)
    form.append(section)
  }
  if (!complete()) openDetail(action.label, form)
}
function renderControls() {
  const bar = byId('commands')
  const menu = actions().slice().sort((a, b) => Number(a.action_type === 'stand_by') - Number(b.action_type === 'stand_by'))
  bar.replaceChildren()
  const visible = menu.length > 3 ? 2 : 3
  for (const action of menu.slice(0, visible)) bar.append(actionButton(action))
  if (menu.length > visible) {
    bar.append(button('全部行动 ›', () => {
      const list = element('div', undefined, 'menu')
      list.append(...menu.map(a => actionButton(a)))
      openDetail('全部行动', list)
    }))
  } else if (!menu.length && view.phase !== 'over') {
    bar.append(element('span', readOnly ? '只读视角' : '等待回合', 'waiting'))
  }
}

/** 同一张物资可能有多个用途；只展示本次动作枚举中明确包含它的选项。 */
function matchingActions(field, value) {
  if (value == null) return []
  return actions().filter(a => a.payload_schema.properties[field]?.oneOf?.some(c => c.const === value))
}
function shortcuts(field, value) {
  return matchingActions(field, value).map(a => actionButton(a, { [field]: value }))
}
function reveal(card, context = '', extra = []) {
  const info = element('div', undefined, 'info')
  if (context) info.append(element('p', context, 'context'))
  info.append(element('p', card.detail))
  const choices = element('div', undefined, 'options')
  if (card.pick && !card.instance_id) choices.append(...shortcuts(card.pick.field, card.pick.value))
  choices.append(...shortcuts('card_id', card.instance_id), ...shortcuts('slot', card.instance_id), ...extra)
  info.append(choices)
  const row = element('div', undefined, 'preview')
  row.append(image(card.asset_id, card.alt), info)
  openDetail(card.alt, row)
}
function roleCardOf(entry) {
  const info = ROLE_INFO[entry.role] || { key: 'captain', ability: '' }
  return {
    asset_id: 'char-' + info.key,
    alt: entry.role,
    detail: '体型 ' + entry.size + ' · 生存分 ' + entry.survival + '。' + info.ability,
    key: info.key,
    ability: info.ability,
  }
}
function itemCardOf(kind, extra = {}) {
  const [key, name, effect] = ITEM_INFO[kind] || ['water', '物资', '']
  return { asset_id: 'prov-' + key, alt: name, detail: effect, ...extra }
}
function hasActionChoice(type, field, value) {
  return actions().some(a => a.action_type === type && a.payload_schema.properties[field]?.oneOf?.some(c => c.const === value))
}
function renderBoat(state, animate) {
  const crew = byId('crew')
  const old = new Map([...crew.children].map(n => [n.dataset.actor, n.getBoundingClientRect()]))
  crew.replaceChildren()
  const count = state.bow_to_stern.length
  crew.className = count > 5 ? 'crowded' : ''
  crew.style.setProperty('--count', count)
  for (const [index, id] of state.bow_to_stern.entries()) {
    const entry = state.crew.find(p => p.actor_id === id)
    const player = view.players.find(p => p.actor_id === id)
    const role = roleCardOf(entry)
    const gear = (entry.shown || []).map(item => itemCardOf(item.kind, { instance_id: item.slot }))
    for (const kind of entry.treasures || []) gear.push(itemCardOf(kind))
    const place = index === 0 ? '船头' : index === count - 1 ? '船尾' : '船位 ' + (index + 1)
    const flags = []
    if (entry.status !== '清醒') flags.push(entry.status)
    if (entry.parasol_open) flags.push('阳伞已开')
    if (entry.drinks > 0) flags.push('饮酒')
    if (entry.wet) flags.push('落水')
    if (entry.thirst > 0) flags.push('口渴 ×' + entry.thirst)
    if (entry.side === 'attack') flags.push('进攻')
    if (entry.side === 'defend') flags.push('防守')
    if (entry.rowed) flags.push('已划船')
    if (entry.fought) flags.push('已争斗')
    const details = [player.display_name, place, entry.status, '受伤 ' + entry.wounds + '/' + entry.size,
      '力量 ' + entry.strength, '手牌 ' + entry.hand_count, ...flags.filter(f => f !== entry.status)]
    const node = button('', () => {
      const items = gear.map(c => button(c.alt, () => reveal(c, entry.role + ' · 公开物品')))
      reveal(role, details.join(' · '), [...items, ...shortcuts('target_id', id)])
    }, 'seat')
    node.dataset.actor = id
    node.classList.toggle('active', view.active_speaker_id === id)
    node.classList.toggle('out', entry.status !== '清醒')
    node.title = details.concat(gear.map(c => c.alt)).join(' · ')
    node.setAttribute('aria-label', entry.role + ' · ' + node.title)
    node.append(tile(portraits.indexOf(role.key), 2))
    if (view.viewer_id === id) node.append(element('span', '你', 'you'))
    if (gear.length) node.append(element('span', '物品 ' + gear.length, 'gear'))
    if (flags.length && view.phase !== 'over') node.append(element('span', flags.join(' · '), 'flags'))
    const hearts = element('span', undefined, 'hearts')
    const hp = Math.max(0, entry.size - entry.wounds)
    hearts.append(element('span', '♥'.repeat(hp)), element('span', '♥'.repeat(entry.size - hp), 'lost'))
    const stats = element('span', undefined, 'stats')
    stats.append(element('span', '⚔︎ ' + entry.strength), element('i', undefined, 'hand-icon'), String(entry.hand_count))
    node.append(element('strong', entry.role), hearts, stats)
    crew.append(node)
  }
  if (animate) {
    for (const node of crew.children) {
      const from = old.get(node.dataset.actor)
      if (!from) continue
      const to = node.getBoundingClientRect()
      const dx = from.left - to.left
      const dy = from.top - to.top
      if (dx || dy) node.animate([{ transform: 'translate(' + dx + 'px,' + dy + 'px)' }, { transform: 'none' }], { duration: 380, easing: 'ease-out' })
    }
  }
}
function renderSea(state) {
  byId('day').textContent = '第 ' + view.round_num + ' 天'
  byId('gulls').replaceChildren()
  for (let i = 0; i < 4; i++) byId('gulls').append(element('i', undefined, i < state.gulls ? 'found' : ''))
  byId('gulls').append(state.gulls + '/4')
  byId('gulls').setAttribute('aria-label', '已发现 ' + state.gulls + ' 只海鸥')
  const sea = byId('sea')
  sea.replaceChildren()
  root.dataset.weather = ''
  if (state.weather_id != null && WEATHER_INFO[state.weather_id]) {
    const [alt, detail] = WEATHER_INFO[state.weather_id]
    const card = { asset_id: 'weather-' + state.weather_id, alt, detail }
    root.dataset.weather = alt
    const btn = button(alt, () => reveal(card), 'weather')
    btn.title = detail
    sea.append(btn)
  }
  if (state.chart_id != null) {
    const card = {
      asset_id: 'nav-' + String(state.chart_id).padStart(2, '0'),
      alt: '航行牌',
      detail: state.chart || '',
    }
    const btn = button(card.alt, () => reveal(card), 'chart')
    btn.title = card.detail
    sea.append(btn)
  }
  for (const [id, label, count] of [
    ['provisions', '物资堆', state.supply_count ?? 0],
    ['navigation', '航行牌库', state.nav_count ?? 0],
  ]) {
    const pile = byId(id)
    pile.replaceChildren(tile(id === 'provisions' ? 0 : 1, 5), element('strong', label + ' ' + count))
    pile.classList.toggle('empty', !count)
    if (id === 'navigation' && state.rowing_count) pile.append(element('small', '划船堆 ' + state.rowing_count))
  }
}

function highlightDraft() {
  const chosen = draft.state.payload || {}
  for (const btn of byId('cards').querySelectorAll('.face')) {
    btn.classList.toggle('picked', btn.dataset.value !== undefined &&
      String(chosen[btn.dataset.field]) === btn.dataset.value)
  }
}
/** 按实际宽度分页，缩放后仍能触及最后一张牌。 */
function paginate(hand) {
  const pager = element('div', undefined, 'pager')
  const label = element('span')
  let start = 0
  const prev = button('‹', () => layout(-1))
  const next = button('›', () => layout(1))
  prev.setAttribute('aria-label', '上一页卡牌')
  next.setAttribute('aria-label', '下一页卡牌')
  pager.append(prev, label, next)
  hand.after(pager)
  function layout(delta = 0) {
    const capacity = Math.max(1, Math.min(8, Math.floor((hand.clientWidth - 16) / (window.innerHeight <= 550 ? 72 : 78))))
    const count = hand.childElementCount
    const maxStart = Math.floor((count - 1) / capacity) * capacity
    start = Math.min(maxStart, Math.max(0, (Math.floor(start / capacity) + delta) * capacity))
    Array.from(hand.children).forEach((btn, i) => { btn.hidden = i < start || i >= start + capacity })
    pager.hidden = maxStart === 0
    prev.disabled = start === 0
    next.disabled = start === maxStart
    label.textContent = (start + 1) + ' – ' + Math.min(start + capacity, count) + ' / ' + count
  }
  layout()
  handLayout = layout
}
let handLayout
window.addEventListener('resize', () => handLayout?.())
function seatZones() {
  const priv = view.private_state || {}
  const zones = []
  if (Array.isArray(priv.hand) && priv.hand.length) {
    zones.push({
      id: 'hand',
      slot: 'hand',
      label: '你的手牌',
      cards: priv.hand.map(c => itemCardOf(c.kind, {
        instance_id: c.card_id,
        pick: hasActionChoice('show', 'card_id', c.card_id) ? { field: 'card_id', value: c.card_id } : undefined,
      })),
    })
  }
  if (Array.isArray(priv.packet) && priv.packet.length) {
    zones.push({
      id: 'packet',
      slot: 'choices',
      label: '留下一张补给',
      cards: priv.packet.map(c => itemCardOf(c.kind, {
        pick: hasActionChoice('take', 'card_id', c.card_id) ? { field: 'card_id', value: c.card_id } : undefined,
      })),
    })
  }
  if (Array.isArray(priv.courses) && priv.courses.length) {
    const courseAction = view.allowed_actions.find(a => a.action_type === 'keep_course' || a.action_type === 'choose_course')
    const options = courseAction?.payload_schema?.properties?.course?.oneOf || []
    if (options.length) {
      zones.push({
        id: 'courses',
        slot: 'choices',
        label: courseAction.action_type === 'keep_course' ? '划船 · 选择航行牌' : '掌舵 · 选择航线',
        cards: options.map(opt => ({
          asset_id: 'nav-' + String(opt.const).padStart(2, '0'),
          alt: '航行牌',
          detail: opt.title,
          pick: hasActionChoice(courseAction.action_type, 'course', opt.const)
            ? { field: 'course', value: opt.const }
            : undefined,
        })),
      })
    }
  }
  return zones
}
function renderCards() {
  handLayout = undefined
  const cards = byId('cards')
  cards.replaceChildren()
  const zones = seatZones()
  const zone = zones.find(z => z.id === zoneId) || zones.find(z => z.slot === 'choices') || zones[0]
  if (!zone) {
    cards.append(element('p', secret.hidden ? view.public_state.last_event : '暂无手牌', 'waiting'))
    return
  }
  if (zones.length > 1) {
    const tabs = element('div', undefined, 'tabs')
    for (const z of zones) {
      const tab = button(z.label + ' ' + z.cards.length, () => { zoneId = z.id; renderCards() })
      tab.setAttribute('aria-pressed', String(z === zone))
      tabs.append(tab)
    }
    cards.append(tabs)
  }
  const hand = element('div', undefined, 'hand')
  hand.dataset.slot = zone.slot
  const count = zone.cards.length
  hand.classList.toggle('spread', count <= 4)
  for (const [i, card] of zone.cards.entries()) {
    const name = zone.id === 'courses' ? '航线 ' + (i + 1) : card.alt
    const face = button('', () => {
      // 补给和航线只有一种用途时点牌即选，再点已选牌可查看详情。划船仍需选择去向。
      if (zone.slot === 'choices' && card.pick && !face.classList.contains('picked') && !draft.busy) {
        const { field, value } = card.pick
        const matches = matchingActions(field, value)
        if (matches.length === 1) return choose(matches[0], { [field]: value })
      }
      reveal(card, zone.label)
    }, 'face')
    const art = supplies.indexOf(card.asset_id.slice(5).replace(/^painting-.*/, 'painting'))
    const angle = (i - (count - 1) / 2) * (count <= 2 ? 5 : 3)
    face.style.setProperty('--tilt', angle + 'deg')
    face.title = card.detail || card.alt
    face.setAttribute('aria-label', name + ' · ' + face.title)
    if (card.instance_id || card.pick) {
      face.dataset.field = card.pick?.field || 'card_id'
      face.dataset.value = card.instance_id ?? card.pick.value
    }
    face.append(element('strong', name))
    if (art >= 0) {
      face.append(tile(art + 4, 5))
      if (card.asset_id.startsWith('prov-painting')) face.append(element('small', card.detail))
    } else face.append(image(card.asset_id, name))
    hand.append(face)
  }
  cards.append(hand)
  if (count > 2) paginate(hand)
  highlightDraft()
}
function hideSecrets() {
  byId('peek').hidden = true
  byId('peek').replaceChildren()
}
function showSecrets() {
  if (secret.hidden || dialog.open) return
  const peek = byId('peek')
  peek.replaceChildren()
  for (const s of relations()) {
    const row = element('span', s.label + ' · ' + s.content)
    row.prepend(image(s.asset_id, ''))
    peek.append(row)
  }
  peek.hidden = false
}
function secrets() {
  return view.ui_directives.find(d => d.component === 'secret_drawer')?.entries || []
}
function relations() {
  return secrets().filter(s => ['爱恋', '憎恨'].includes(s.label))
}
secret.onpointerdown = e => {
  if (e.button !== 0 || !e.isPrimary) return
  secret.setPointerCapture(e.pointerId)
  showSecrets()
}
secret.oncontextmenu = e => e.preventDefault()
secret.onkeydown = e => {
  if (e.key === ' ' || e.key === 'Enter') {
    e.preventDefault()
    if (!e.repeat) showSecrets()
  }
}
for (const event of ['pointerup', 'lostpointercapture', 'pointercancel', 'blur', 'keyup']) {
  secret.addEventListener(event, hideSecrets)
}
window.addEventListener('blur', hideSecrets)
document.addEventListener('visibilitychange', hideSecrets)

function renderResults(state) {
  byId('results').hidden = view.phase !== 'over'
  byId('ledger').replaceChildren()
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

function renderStatus(state) {
  const actor = state.crew.find(p => p.actor_id === view.active_speaker_id)
  const phase = phases[view.phase] || '等待出航'
  const supply = view.phase === 'supply' && actor
  byId('turn').textContent = supply ? actor.role + '正在挑选补给' + (actor.actor_id === view.viewer_id ? '' : '…') : phase
  byId('instruction').textContent = state.summary
  byId('instruction').hidden = supply && actor.actor_id !== view.viewer_id
  byId('phase').title = state.summary
  const trade = secrets().filter(s => ['交易出价', '交易回礼'].includes(s.label))
  byId('exchange').hidden = !trade.length
  byId('exchange').textContent = trade.map(s => s.label + '：' + s.content).join(' · ')
  secret.hidden = !relations().length
}

/** 创建卡背罗盘徽章，全程纯 DOM 构造以满足严格 CSP。 */
function compassSvg() {
  const ns = 'http://www.w3.org/2000/svg'
  const svg = document.createElementNS(ns, 'svg')
  svg.setAttribute('viewBox', '0 0 48 48')
  svg.setAttribute('aria-hidden', 'true')
  const ring = document.createElementNS(ns, 'circle')
  ring.setAttribute('cx', '24')
  ring.setAttribute('cy', '24')
  ring.setAttribute('r', '18')
  ring.setAttribute('fill', 'none')
  ring.setAttribute('stroke', 'currentColor')
  ring.setAttribute('stroke-width', '1.4')
  const star = document.createElementNS(ns, 'path')
  star.setAttribute('fill', 'currentColor')
  star.setAttribute('d', 'M24 2L27 17L39 9L31 21L46 24L31 27L39 39L27 31L24 46L21 31L9 39L17 27L2 24L17 21L9 9L21 17Z')
  const core = document.createElementNS(ns, 'circle')
  core.setAttribute('cx', '24')
  core.setAttribute('cy', '24')
  core.setAttribute('r', '3.2')
  core.setAttribute('fill', '#0a2428')
  core.setAttribute('stroke', 'currentColor')
  svg.append(ring, star, core)
  return svg
}

function ceremonyWait(ms, token) {
  return new Promise(resolve => {
    const id = setTimeout(() => {
      ceremonyTimers.delete(id)
      resolve(token === ceremonyToken)
    }, ms)
    ceremonyTimers.add(id)
  })
}

function stopCeremony() {
  ceremonyToken++
  if (ceremonyCancel) {
    const cancel = ceremonyCancel
    ceremonyCancel = null
    cancel()
  }
  for (const id of ceremonyTimers) clearTimeout(id)
  ceremonyTimers.clear()
  for (const anim of ceremonyEl.getAnimations()) anim.cancel()
  for (const anim of ceremonyRelations.getAnimations()) anim.cancel()
  ceremonyActive = false
  ceremonyEl.hidden = true
  ceremonyEl.style.opacity = ''
  sceneEl.classList.remove('ceremony-open')
  ceremonySpread.replaceChildren()
  ceremonyRelations.replaceChildren()
  ceremonyRelations.hidden = true
  ceremonyFoot.replaceChildren()
}
byId('ceremony-skip').onclick = () => stopCeremony()
document.addEventListener('keydown', e => {
  if (e.key === 'Escape' && ceremonyActive) stopCeremony()
})

function shouldAutoCeremony() {
  if (!motion || readOnly || !view || !view.public_state?.crew) return false
  if (view.round_num !== 1 || view.phase !== 'supply') return false
  if (view.phase_seq > view.public_state.crew.length) return false
  if (!view.players.some(p => p.actor_id === view.viewer_id)) return false
  return !seenCeremony.has(view.room_id + ':' + view.viewer_id)
}

function fillDrawFront(cardEl, member) {
  cardEl.dataset.actor = member.actorId
  cardEl.classList.toggle('is-you', member.isYou)
  const front = cardEl.querySelector('.draw-front')
  front.replaceChildren()
  const owner = element('div', undefined, 'draw-owner')
  if (member.isYou) owner.append(element('span', '你', 'draw-you-tag'))
  owner.append(element('span', member.displayName))
  const portrait = tile(member.portraitIdx, 2)
  const roleName = element('strong', member.entry.role, 'draw-role')
  const meta = element('div', undefined, 'draw-meta')
  meta.append(
    element('span', '♥ ' + member.entry.size, 'hp'),
    element('span', '★ ' + member.entry.survival + '分', 'pts')
  )
  front.append(owner, portrait, roleName, meta)
  cardEl.setAttribute('aria-label', member.displayName + ' 抽到 ' + member.entry.role)
}

/** 开局互动盲抽仪式：洗牌摊牌 → 玩家亲手抽牌 → 其余席位依次亮牌 → 本席秘密爱恨 → 按顺位登船落座。 */
async function startCeremony({ replay = false } = {}) {
  if (!view || !view.public_state?.crew) return
  stopCeremony()
  const token = ++ceremonyToken
  const state = view.public_state
  seenCeremony.add(view.room_id + ':' + view.viewer_id)
  ceremonyActive = true
  document.scrollingElement.scrollTop = 0
  hideSecrets()
  if (dialog.open) dialog.close()
  sceneEl.classList.add('ceremony-open')
  ceremonyEl.hidden = false
  ceremonyEl.scrollTop = 0

  const cast = [...view.players]
    .sort((a, b) => a.seat_no - b.seat_no)
    .map(p => {
      const entry = state.crew.find(c => c.actor_id === p.actor_id)
      const roleCard = roleCardOf(entry)
      return {
        actorId: p.actor_id,
        displayName: p.display_name,
        entry,
        roleCard,
        ability: roleCard.ability,
        portraitIdx: portraits.indexOf(roleCard.key),
        isYou: p.actor_id === view.viewer_id,
      }
    })
  const count = cast.length
  const poolCount = poolSizes[state.edition] || count
  const you = cast.find(c => c.isYou)
  const others = cast.filter(c => !c.isYou)

  ceremonyStep.textContent = '正在洗混角色牌组…'
  ceremonySub.textContent = state.edition + '（' + poolCount + ' 名候选）· 即将为 ' + count + ' 位登船者分配身份'
  ceremonySpread.replaceChildren()
  ceremonySpread.style.setProperty('--draw-count', count)
  ceremonySpread.classList.toggle('crowded', count > 5)
  ceremonySpread.classList.toggle('quad', count <= 4)
  ceremonyRelations.hidden = true
  ceremonyRelations.replaceChildren()
  ceremonyFoot.replaceChildren()

  const cards = []
  for (let i = 0; i < count; i++) {
    const card = element('button', undefined, 'draw-card')
    card.type = 'button'
    card.disabled = true
    card.setAttribute('aria-label', '暗置角色牌 ' + (i + 1))
    const inner = element('div', undefined, 'draw-inner')
    const back = element('div', undefined, 'draw-face draw-back')
    back.append(
      element('span', numerals[i] || String(i + 1), 'numeral'),
      compassSvg(),
      element('span', '命运之签', 'hint')
    )
    const front = element('div', undefined, 'draw-face draw-front')
    inner.append(back, front)
    card.append(inner)
    ceremonySpread.append(card)
    cards.push(card)
  }

  // 阶段一：牌堆居中洗牌并摊开
  const box = ceremonySpread.getBoundingClientRect()
  const cx = box.left + box.width / 2
  const cy = box.top + box.height / 2
  cards.forEach((card, i) => {
    const r = card.getBoundingClientRect()
    const dx = cx - (r.left + r.width / 2)
    const dy = cy - (r.top + r.height / 2)
    const side = i % 2 === 0 ? -1 : 1
    card.animate([
      { transform: `translate(${dx}px,${dy}px) scale(.88) rotate(${side * 4}deg)`, opacity: 0 },
      { transform: `translate(${dx}px,${dy}px) scale(.94) rotate(${side * 2}deg)`, opacity: 1, offset: .18 },
      { transform: `translate(${dx + side * 30}px,${dy - 6}px) scale(.95) rotate(${side * 8}deg)`, offset: .42 },
      { transform: `translate(${dx}px,${dy}px) scale(.94) rotate(0deg)`, offset: .64 },
      { transform: 'none', opacity: 1 }
    ], { duration: 840, delay: i * 42, easing: 'cubic-bezier(.22,.85,.3,1)', fill: 'backwards' })
  })
  if (!await ceremonyWait(860 + count * 42, token)) return

  // 阶段二：玩家亲手点选一张暗牌揭晓本席角色
  let pickedIdx = -1
  if (you) {
    ceremonyStep.textContent = '请点选一张暗牌，揭晓你的身份'
    ceremonySub.textContent = '点选任意一张命运之签；其余 ' + others.length + ' 位船员将在你翻牌后依次揭晓'
    pickedIdx = await new Promise(resolve => {
      let done = false
      const pick = index => {
        if (done) return
        done = true
        ceremonyCancel = null
        resolve(index)
      }
      ceremonyCancel = () => pick(-1)
      cards.forEach((card, i) => {
        card.disabled = false
        card.classList.add('pickable')
        card.onclick = () => pick(i)
      })
      ceremonyFoot.replaceChildren(button('帮我随机抽一张', () => {
        pick(Math.floor(Math.random() * count))
      }, 'ceremony-cta'))
    })
    if (token !== ceremonyToken || pickedIdx < 0) return
    cards.forEach(card => {
      card.disabled = true
      card.classList.remove('pickable')
      card.onclick = null
    })
    ceremonyFoot.replaceChildren()
    fillDrawFront(cards[pickedIdx], you)
    cards[pickedIdx].classList.add('flipped')
    cards[pickedIdx].animate([
      { transform: 'translateY(-10px) scale(1.06)' },
      { transform: 'translateY(-4px) scale(1.03)', offset: .6 },
      { transform: 'none' }
    ], { duration: 640, easing: 'ease-out' })
    ceremonyStep.textContent = '你抽到了「' + you.entry.role + '」'
    ceremonySub.textContent = '体型 ' + you.entry.size + ' · 生存 ' + you.entry.survival + ' 分 · ' + (you.ability || you.roleCard.detail)
    if (!await ceremonyWait(920, token)) return
  }

  // 阶段三：其余席位依次翻牌揭晓
  const remainingSlots = cards.map((_, i) => i).filter(i => i !== pickedIdx)
  ceremonyStep.textContent = you ? '其余幸存者依次揭晓身份…' : '幸存者依次揭晓身份…'
  ceremonySub.textContent = '共 ' + count + ' 名角色，全部翻开后将按角色固有顺位登船'
  for (let i = 0; i < remainingSlots.length; i++) {
    const slot = remainingSlots[i]
    const member = others[i]
    if (!member) break
    fillDrawFront(cards[slot], member)
    cards[slot].classList.add('flipped')
    if (!await ceremonyWait(220, token)) return
  }
  if (!await ceremonyWait(560, token)) return

  // 阶段四：仅本席玩家揭晓私密爱恨牌（旁观者零泄密跳过）
  const rels = relations()
  if (rels.length) {
    ceremonyStep.textContent = '你的秘密牵绊已送达'
    ceremonySub.textContent = '仅你本人可见 · 入座后按住“查看爱恨”可再次查看'
    ceremonyRelations.replaceChildren()
    ceremonyRelations.hidden = false
    const relCards = rels.map(rel => {
      const isLove = rel.label === '爱恋'
      const card = element('div', undefined, 'rel-card ' + (isLove ? 'is-love' : 'is-hate'))
      const inner = element('div', undefined, 'rel-inner')
      const back = element('div', undefined, 'rel-face rel-back')
      back.append(
        element('i', undefined, 'tile ' + (isLove ? 'rose' : 'skull')),
        element('span', isLove ? '所爱之人' : '所恨之人')
      )
      const front = element('div', undefined, 'rel-face rel-front')
      const info = element('div', undefined, 'rel-info')
      info.append(
        element('span', isLove ? '♥ 爱恋目标' : '☠ 憎恨目标', 'rel-tag'),
        element('strong', rel.content, 'rel-target'),
        element('span', isLove ? 'TA 存活可为你加分' : 'TA 葬身大海可为你加分', 'rel-note')
      )
      front.append(image(rel.asset_id, rel.content), info)
      inner.append(back, front)
      card.append(inner)
      ceremonyRelations.append(card)
      return card
    })
    ceremonyRelations.animate([
      { opacity: 0, transform: 'translateY(16px) scale(.94)' },
      { opacity: 1, transform: 'none' }
    ], { duration: 360, easing: 'ease-out' })
    if (!await ceremonyWait(200, token)) return
    relCards[0]?.classList.add('flipped')
    if (!await ceremonyWait(320, token)) return
    relCards[1]?.classList.add('flipped')

    await new Promise(resolve => {
      let settled = false
      const proceed = () => {
        if (settled) return
        settled = true
        ceremonyCancel = null
        resolve()
      }
      ceremonyCancel = proceed
      const board = button('立即登船入座', proceed, 'ceremony-cta')
      ceremonyFoot.replaceChildren(board)
      ceremonyEl.scrollTop = 0
      const id = setTimeout(() => {
        ceremonyTimers.delete(id)
        proceed()
      }, 2400)
      ceremonyTimers.add(id)
    })
    if (token !== ceremonyToken) return
  }

  // 阶段五：按船头到船尾顺位飞入救生艇落座
  const latestState = view.public_state
  const bowOrder = latestState.bow_to_stern
  const bowNames = bowOrder.map(id => latestState.crew.find(c => c.actor_id === id)?.role).filter(Boolean)
  ceremonyStep.textContent = '按船头至船尾顺位登船'
  ceremonySub.textContent = '本局顺位：' + bowNames.join(' → ')
  ceremonyFoot.replaceChildren()

  if (!ceremonyRelations.hidden && !secret.hidden) {
    const sRect = secret.getBoundingClientRect()
    const rRect = ceremonyRelations.getBoundingClientRect()
    const rdx = (sRect.left + sRect.width / 2) - (rRect.left + rRect.width / 2)
    const rdy = (sRect.top + sRect.height / 2) - (rRect.top + rRect.height / 2)
    ceremonyRelations.animate([
      { transform: 'none', opacity: 1 },
      { transform: `translate(${rdx}px,${rdy}px) scale(.24)`, opacity: 0 }
    ], { duration: 420, easing: 'cubic-bezier(.4,0,.2,1)', fill: 'forwards' })
  }

  for (const card of cards) {
    const actorId = card.dataset.actor
    const target = byId('crew').querySelector('.seat[data-actor="' + CSS.escape(actorId) + '"]')
    if (!target) continue
    const from = card.getBoundingClientRect()
    const to = target.getBoundingClientRect()
    const dx = (to.left + to.width / 2) - (from.left + from.width / 2)
    const dy = (to.top + to.height / 2) - (from.top + from.height / 2)
    const sx = to.width / Math.max(1, from.width)
    const sy = to.height / Math.max(1, from.height)
    const bowIdx = Math.max(0, bowOrder.indexOf(actorId))
    card.animate([
      { transform: 'none', opacity: 1 },
      { transform: `translate(${dx}px,${dy}px) scale(${sx},${sy})`, opacity: .88 }
    ], { duration: 520, delay: bowIdx * 55, easing: 'cubic-bezier(.22,.82,.26,1)', fill: 'forwards' })
  }

  const totalFlight = 540 + count * 55
  ceremonyEl.animate([{ opacity: 1 }, { opacity: 0 }], {
    duration: 280,
    delay: Math.max(220, totalFlight - 260),
    easing: 'ease-in',
    fill: 'forwards'
  })
  if (!await ceremonyWait(totalFlight + 40, token)) return
  stopCeremony()

  // 落座与爱恨提示微光反馈
  for (const node of byId('crew').children) {
    node.classList.remove('landed')
    void node.offsetWidth
    node.classList.add('landed')
  }
  if (!secret.hidden) {
    secret.classList.remove('secret-ping')
    void secret.offsetWidth
    secret.classList.add('secret-ping')
  }
  setTimeout(() => {
    for (const node of byId('crew').children) node.classList.remove('landed')
    secret.classList.remove('secret-ping')
  }, 900)
}

/** 仅对本席刚收到的实体牌演出。只读跳转、换房和换视角直接展示最终牌面。 */
function animateDraw(previous) {
  const known = new Set((Array.isArray(previous.private_state?.hand) ? previous.private_state.hand : []).map(c => c.card_id))
  const pile = byId('provisions').getBoundingClientRect()
  for (const face of byId('cards').querySelectorAll('[data-slot="hand"] .face:not([hidden])')) {
    if (known.has(face.dataset.value)) continue
    const to = face.getBoundingClientRect()
    face.animate([
      { translate: (pile.left - to.left) + 'px ' + (pile.top - to.top) + 'px', scale: .48, opacity: 0 },
      { translate: '0 0', scale: 1, opacity: 1 }
    ], { duration: 360, easing: 'ease-out' })
  }
}
let autoHeight = false
function reportHeight() {
  if (!autoHeight) return
  const height = Math.ceil(root.getBoundingClientRect().height)
  if (Number.isFinite(height) && height > 0) {
    parent.postMessage({ type: 'resize', height }, '*')
  }
}
window.addEventListener('message', ({ source, data }) => {
  if (source !== parent || !data) return
  if (data.type === 'layout_mode') {
    autoHeight = data.height === 'auto'
    document.documentElement.classList.toggle('allocated', !autoHeight)
    if (autoHeight) reportHeight()
    return
  }
  if (data.type !== 'view_sync' || !data.view) return
  const prev = view
  const wasReadOnly = readOnly
  view = data.view
  readOnly = data.read_only !== false
  const state = view.public_state
  const roomSwitched = prev?.room_id !== view.room_id || prev?.viewer_id !== view.viewer_id
  if (ceremonyActive && (roomSwitched || readOnly || view.phase === 'over')) stopCeremony()
  const next = JSON.stringify([view.room_id, view.viewer_id, view.phase_seq, view.phase, readOnly])
  if (next !== revision || JSON.stringify(prev?.allowed_actions) !== JSON.stringify(view.allowed_actions)) {
    revision = next
    zoneId = undefined
    byId('error').hidden = true
    hideSecrets()
    dialog.close()
    body.replaceChildren()
  }
  root.classList.toggle('motion', motion)
  const animate = motion && !readOnly && !wasReadOnly && !ceremonyActive && prev?.room_id === view.room_id &&
    prev.viewer_id === view.viewer_id && view.phase_seq > prev.phase_seq
  renderBoat(state, animate && prev.public_state.bow_to_stern.join() !== state.bow_to_stern.join())
  renderSea(state)
  renderStatus(state)
  renderCards()
  renderControls()
  renderResults(state)
  reportHeight()
  if (animate) animateDraw(prev)
  if (!ceremonyActive && shouldAutoCeremony()) void startCeremony()
})
new ResizeObserver(reportHeight).observe(root)
parent.postMessage({ type: 'ready' }, '*')
