// PROTOTYPE (#398 timeline, #399 analytics): 3 variants each, switched by ?t= and ?a= and the bottom bar.
// Phases are derived from events.md by actor (a guess; see PHASE). Analytics uses analytics.json (stand-in for OTel).
const PH = ['Spec', 'Enrich', 'Build', 'Trial', 'Owner', 'Apply', 'Foreman']; // fixed categorical order = slots 1..7
const PH_LABEL = { Owner: 'Waiting on owner' };
const GR = ['Spec', 'Build', 'Review', 'Foreman'];
function PHASE(e) {
  if (e.actor === 'user' || /approved by owner/.test(e.what)) return 'Owner';
  if (['router', 'spec', 'research'].includes(e.actor)) return 'Spec';
  if (e.actor === 'enrich') return 'Enrich';
  if (['builder', 'gate'].includes(e.actor)) return 'Build';
  if (e.actor === 'trial') return 'Trial';
  if (/apply/.test(e.what)) return 'Apply';
  return 'Foreman';
}
const P = new URLSearchParams(location.search);
let TV = P.get('t') || 'A', AV = P.get('a') || 'A';
const fmtD = m => m >= 60 ? `${Math.floor(m / 60)} h ${Math.round(m % 60)} min` : `${Math.round(m)} min`;
const fmtT = d => d.toTimeString().slice(0, 5);
const k = n => n == null ? 'not measured' : n >= 1e6 ? (n / 1e6).toFixed(2) + 'M' : Math.round(n / 1000) + 'k';
const escH = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

// tooltip
const tip = document.createElement('div'); tip.id = 'tip'; document.body.appendChild(tip);
document.addEventListener('mousemove', e => {
  const t = e.target.closest('[data-tip]');
  if (!t) { tip.style.display = 'none'; return; }
  tip.innerHTML = t.dataset.tip; tip.style.display = 'block';
  tip.style.left = Math.min(e.clientX + 14, innerWidth - 340) + 'px'; tip.style.top = (e.clientY + 14) + 'px';
});

function segments(ev) {
  const segs = [];
  for (let i = 0; i < ev.length - 1; i++) {
    const a = new Date(ev[i].t), b = new Date(ev[i + 1].t), ph = PHASE(ev[i + 1]);
    const last = segs.at(-1);
    if (last && last.ph === ph) { last.b = b; last.ev.push(ev[i + 1]); }
    else segs.push({ ph, a, b, ev: [ev[i + 1]] });
  }
  // blips under 2 min (a quick answer, a foreman hand-off) fold into the stretch before them
  const out = [];
  for (const s of segs) { const p = out.at(-1); if (p && (s.b - s.a) < 12e4 && ['Owner', 'Foreman'].includes(s.ph)) { p.b = s.b; p.ev.push(...s.ev); } else if (p && p.ph === s.ph) { p.b = s.b; p.ev.push(...s.ev); } else out.push(s); }
  return out;
}
const segTip = s => `<b>${PH_LABEL[s.ph] || s.ph}</b> · ${fmtT(s.a)}–${fmtT(s.b)} · ${fmtD((s.b - s.a) / 6e4)}<br>${s.ev.slice(0, 6).map(e => `<div class="tl-ev">${fmtT(new Date(e.t))} ${escH(e.actor)}: ${escH(e.what.slice(0, 110))}</div>`).join('')}${s.ev.length > 6 ? `<div class="tl-ev">+${s.ev.length - 6} more</div>` : ''}`;
const isFail = e => e.actor === 'foreman' && /stopped .*timeout/i.test(e.what);

function timelineA(ev) { // Gantt: one lane per phase
  const segs = segments(ev), t0 = new Date(ev[0].t), t1 = new Date(ev.at(-1).t), W = 1000, L = 130, H = 26;
  const x = d => L + (d - t0) / (t1 - t0) * (W - L - 10);
  const lanes = PH.filter(p => segs.some(s => s.ph === p));
  let svg = `<svg viewBox="0 0 ${W} ${lanes.length * H + 34}" class="viz">`;
  for (let h = new Date(t0); h <= t1; h = new Date(h.getTime() + 36e5)) {
    const hh = new Date(h); hh.setMinutes(0); if (hh < t0) continue;
    svg += `<line x1="${x(hh)}" x2="${x(hh)}" y1="0" y2="${lanes.length * H}" class="grid"/><text x="${x(hh)}" y="${lanes.length * H + 16}" class="axis" text-anchor="middle">${fmtT(hh)}</text>`;
  }
  lanes.forEach((p, i) => {
    svg += `<text x="${L - 8}" y="${i * H + 17}" text-anchor="end" class="lbl">${PH_LABEL[p] || p}</text>`;
    segs.filter(s => s.ph === p).forEach(s => {
      const w = Math.max(3, x(s.b) - x(s.a));
      svg += `<rect x="${x(s.a)}" y="${i * H + 5}" width="${w}" height="${H - 10}" rx="4" style="fill:var(--s${PH.indexOf(p) + 1})" data-tip="${escH(segTip(s))}"/>`;
    });
  });
  ev.filter(isFail).forEach(e => { const X = x(new Date(e.t)); svg += `<g data-tip="${escH('<b>⚠ ' + fmtT(new Date(e.t)) + '</b> ' + e.what)}"><line x1="${X}" x2="${X}" y1="0" y2="${lanes.length * H}" class="fail"/><text x="${X + 3}" y="10" class="failt">⚠ stop</text></g>`; });
  return `<div class="vizcard"><div class="vh">Where the time went · ${fmtD((t1 - t0) / 6e4)} · hover a bar for its events</div>${svg}</svg></div>`;
}

function totals(ev) { const t = {}; segments(ev).forEach(s => t[s.ph] = (t[s.ph] || 0) + (s.b - s.a) / 6e4); return t; }

function timelineB(ev) { // one strip + totals + long waits
  const segs = segments(ev), t0 = new Date(ev[0].t), t1 = new Date(ev.at(-1).t), all = (t1 - t0) / 6e4, tot = totals(ev);
  const strip = segs.map(s => `<div style="flex:${(s.b - s.a) / 6e4 || .2};background:var(--s${PH.indexOf(s.ph) + 1})" data-tip="${escH(segTip(s))}"></div>`).join('');
  const rows = PH.filter(p => tot[p]).sort((a, b) => tot[b] - tot[a]).map(p => `<tr><td><span class="sw" style="background:var(--s${PH.indexOf(p) + 1})"></span>${PH_LABEL[p] || p}</td><td>${fmtD(tot[p])}</td><td>${Math.round(tot[p] / all * 100)}%</td><td><div class="ib" style="width:${tot[p] / all * 100}%;background:var(--s${PH.indexOf(p) + 1})"></div></td></tr>`).join('');
  const long = segs.filter(s => (s.b - s.a) / 6e4 >= 30).map(s => `<li><b>${fmtD((s.b - s.a) / 6e4)}</b> ${PH_LABEL[s.ph] || s.ph}, ${fmtT(s.a)}–${fmtT(s.b)}: ${escH(s.ev.at(-1).what.slice(0, 120))}</li>`).join('');
  return `<div class="vizcard"><div class="vh">${fmtD(all)} from intake to merge</div><div class="strip">${strip}</div>
  <div class="two"><div><div class="vh">Time per phase</div><table class="vt">${rows}</table></div><div><div class="vh">Stretches of 30 min or more</div><ul class="long">${long}</ul></div></div></div>`;
}

function timelineC(ev) { // vertical: one card per phase stretch
  const segs = segments(ev), all = (new Date(ev.at(-1).t) - new Date(ev[0].t)) / 6e4;
  return `<div class="vizcard"><div class="vh">The job, stretch by stretch · bar length = share of the ${fmtD(all)}</div>${segs.map(s => { const m = (s.b - s.a) / 6e4; return `<details class="stretch"><summary><span class="sw" style="background:var(--s${PH.indexOf(s.ph) + 1})"></span><b>${PH_LABEL[s.ph] || s.ph}</b><span class="when">${fmtT(s.a)}–${fmtT(s.b)} · ${fmtD(m)}</span><span class="ibw"><span class="ib" style="width:${Math.max(.5, m / all * 100)}%;background:var(--s${PH.indexOf(s.ph) + 1})"></span></span>${s.ev.some(isFail) ? '<span class="warnc">⚠ stopped</span>' : ''}</summary>${s.ev.map(e => `<div class="tl-ev">${fmtT(new Date(e.t))} <span class="actor ${e.actor}">${e.actor}</span> ${escH(e.what)}</div>`).join('')}</details>`; }).join('')}</div>`;
}

// ---------- analytics ----------
const sum = a => a.reduce((x, y) => x + (y || 0), 0);
const stepTok = s => s.agents.some(a => a.tokens == null) ? null : sum(s.agents.map(a => a.tokens));
function kpis(A) {
  const st = A.steps, agents = sum(st.map(s => s.agents.length)), tok = sum(st.map(stepTok)), wall = (new Date(A.wall.end) - new Date(A.wall.start)) / 6e4;
  return `<div class="kpis"><div><b>${fmtD(wall)}</b>wall time</div><div><b>${k(tok)}</b>subagent tokens</div><div><b>${agents - 1}</b>subagents</div><div><b class="muted">not measured</b>foreman tokens</div><div><b class="muted">needs OTel</b>cost</div></div>`;
}
const note = A => `<p class="vnote">${escH(A._note)}</p>`;

function analyticsA(A) { // table with inline bars, expandable per agent
  const max = Math.max(...A.steps.map(stepTok).filter(Boolean));
  const rows = A.steps.map(s => { const t = stepTok(s), c = `var(--g${GR.indexOf(s.group) + 1})`;
    return `<details class="arow"><summary><span class="an">${s.step}</span><span class="ag">${s.group}</span><span class="am">${s.min == null ? '—' : fmtD(s.min)}</span><span class="aa">${s.agents.length} agent${s.agents.length > 1 ? 's' : ''}</span><span class="at">${k(t)}</span><span class="ibw">${t ? `<span class="ib" style="width:${t / max * 100}%;background:${c}"></span>` : ''}</span><span class="ac">—</span></summary>
      ${s.agents.map(a => `<div class="asub"><span class="an">${a.name}</span><span class="ag">${a.model}</span><span class="am"></span><span class="aa"></span><span class="at">${k(a.tokens)}</span><span class="ibw">${a.tokens ? `<span class="ib" style="width:${a.tokens / max * 100}%;background:${c};opacity:.6"></span>` : ''}</span><span class="ac">—</span></div>`).join('')}</details>`; }).join('');
  return `<div class="vizcard">${kpis(A)}<div class="ahead"><span class="an">Step</span><span class="ag">Group</span><span class="am">Run time</span><span class="aa">Agents</span><span class="at">Tokens</span><span class="ibw"></span><span class="ac">Cost</span></div>${rows}${note(A)}</div>`;
}

function analyticsB(A) { // horizontal bars per step, one segment per agent
  const max = Math.max(...A.steps.map(stepTok).filter(Boolean)), W = 1000, L = 170, H = 30;
  let svg = `<svg viewBox="0 0 ${W} ${A.steps.length * H + 10}" class="viz">`;
  A.steps.forEach((s, i) => {
    svg += `<text x="${L - 8}" y="${i * H + 19}" text-anchor="end" class="lbl">${s.step}</text>`;
    let x = L; const c = `var(--g${GR.indexOf(s.group) + 1})`;
    if (stepTok(s) == null) svg += `<text x="${L}" y="${i * H + 19}" class="axis">not measured: needs OTel</text>`;
    else s.agents.forEach(a => { const w = a.tokens / max * (W - L - 90); svg += `<rect x="${x}" y="${i * H + 6}" width="${Math.max(2, w - 2)}" height="${H - 12}" rx="3" style="fill:${c}" data-tip="${escH(`<b>${s.step} · ${a.name}</b><br>${a.model} · ${k(a.tokens)} tokens`)}"/>`; x += w; });
    if (stepTok(s)) svg += `<text x="${x + 6}" y="${i * H + 19}" class="val">${k(stepTok(s))} · ${s.agents.length} agent${s.agents.length > 1 ? 's' : ''}</text>`;
  });
  const legend = GR.map((g, i) => `<span><span class="sw" style="background:var(--g${i + 1})"></span>${g}</span>`).join('');
  return `<div class="vizcard">${kpis(A)}<div class="vh">Tokens per step · each segment is one agent (hover)</div><div class="legend">${legend}</div>${svg}</svg>${note(A)}</div>`;
}

function analyticsC(A) { // shares + two single-axis small multiples
  const tok = sum(A.steps.map(stepTok)), byG = GR.map(g => ({ g, t: sum(A.steps.filter(s => s.group === g).map(stepTok)) }));
  const share = byG.map((x, i) => x.t ? `<div style="flex:${x.t};background:var(--g${i + 1})" data-tip="${escH(`<b>${x.g}</b> ${k(x.t)} · ${Math.round(x.t / tok * 100)}%`)}"><span>${x.g} ${Math.round(x.t / tok * 100)}%</span></div>` : '').join('');
  const mult = (title, val, fmt) => { const max = Math.max(...A.steps.map(val).filter(v => v != null)); return `<div><div class="vh">${title}</div>${A.steps.map(s => { const v = val(s); return `<div class="mrow"><span>${s.step}</span><span class="ibw">${v != null ? `<span class="ib" style="width:${v / max * 100}%;background:var(--g${GR.indexOf(s.group) + 1})"></span>` : ''}</span><span class="mv">${v == null ? '—' : fmt(v)}</span></div>`; }).join('')}</div>`; };
  return `<div class="vizcard">${kpis(A)}<div class="vh">Where the subagent tokens went</div><div class="strip tall">${share}</div><p class="vnote">Foreman not in the bar: not measured.</p>
  <div class="two">${mult('Tokens', stepTok, k)}${mult('Run time', s => s.min, fmtD)}</div>${note(A)}</div>`;
}

const TL = { A: timelineA, B: timelineB, C: timelineC }, AN = { A: analyticsA, B: analyticsB, C: analyticsC };
const TLN = { A: 'Gantt lanes', B: 'Strip + totals', C: 'Stretches' }, ANN = { A: 'Table', B: 'Bars per agent', C: 'Shares' };
let curTab;
window.afterTab = key => {
  curTab = key;
  if (key === 'events' && $('tlviz') && job.ev.length) $('tlviz').innerHTML = TL[TV](job.ev);
  if (key === 'analytics' && $('anviz')) $('anviz').innerHTML = AN[AV](job.analytics);
  drawBar();
};
const vb = document.createElement('div'); vb.id = 'vbar'; document.body.appendChild(vb);
function drawBar() {
  const show = curTab === 'events' || curTab === 'analytics'; vb.style.display = show ? 'flex' : 'none'; if (!show) return;
  const [V, N, key] = curTab === 'events' ? [TV, TLN, 't'] : [AV, ANN, 'a'];
  vb.innerHTML = `<b>PROTOTYPE · ${curTab === 'events' ? '#398 timeline' : '#399 analytics'}</b>` + Object.keys(N).map(x => `<button class="${x === V ? 'on' : ''}" data-v="${x}">${x} · ${N[x]}</button>`).join('');
  vb.querySelectorAll('button').forEach(b => b.onclick = () => { if (key === 't') TV = b.dataset.v; else AV = b.dataset.v; const u = new URL(location); u.searchParams.set(key, b.dataset.v); history.replaceState(null, '', u); afterTab(curTab); });
}
addEventListener('keydown', e => { if ($('ck').classList.contains('on') || !/^[123]$/.test(e.key) || !['events', 'analytics'].includes(curTab)) return; const v = 'ABC'[+e.key - 1]; if (curTab === 'events') TV = v; else AV = v; afterTab(curTab); });
load($('job').value); // client.js ran load() before this file set afterTab
