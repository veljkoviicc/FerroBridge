// Generates Phase 3 follow-up charts into PHASE3_CHARTS/
// Reads PHASE3_CLIENT_SAMPLES_hsw_opt_nomedal_full.csv (full offline boot timeline) and
// PHASE3_CLIENT_PERLP_CPU_hsw_opt_nomedal_perlp.csv (per-logical-processor samples).
// usage: node make-phase3-followup-charts.js [baseDir]
const fs = require('fs');
const path = require('path');

const base = process.argv[2] || path.join(__dirname, '..');
const outDir = path.join(base, 'PHASE3_CHARTS');
fs.mkdirSync(outDir, { recursive: true });

function parseCsv(text) {
  const rows = []; let row = []; let field = ''; let inQ = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (inQ) {
      if (c === '"') { if (text[i + 1] === '"') { field += '"'; i++; } else inQ = false; }
      else field += c;
    } else if (c === '"') inQ = true;
    else if (c === ',') { row.push(field); field = ''; }
    else if (c === '\n') { row.push(field); field = ''; if (row.some(x => x !== '')) rows.push(row); row = []; }
    else if (c === '\r') {}
    else field += c;
  }
  if (field !== '' || row.length) { row.push(field); if (row.some(x => x !== '')) rows.push(row); }
  const header = rows.shift() || [];
  return rows.map(r => Object.fromEntries(header.map((h, i) => [h.trim().replace(/^\uFEFF/, ''), (r[i] || '').trim()])));
}

const num = v => { const n = Number(v); return isFinite(n) && v !== '' ? n : null; };
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const write = (name, content) => { fs.writeFileSync(path.join(outDir, name), content); console.log('wrote', name); };

function svgDoc(W, H, title, subtitle, body) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">
<rect width="100%" height="100%" fill="#ffffff"/>
<text x="${W / 2}" y="26" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="16" font-weight="bold" fill="#1a1a1a">${esc(title)}</text>
${subtitle ? `<text x="${W / 2}" y="44" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#555">${esc(subtitle)}</text>` : ''}
${body}
</svg>`;
}

// ---------- Chart 1: full offline boot timeline (WS + CPU) ----------
(function () {
  const file = path.join(base, 'PHASE3_CLIENT_SAMPLES_hsw_opt_nomedal_full.csv');
  if (!fs.existsSync(file)) { console.log('skip timeline: missing', file); return; }
  const rows = parseCsv(fs.readFileSync(file, 'utf8'))
    .map(r => ({ t: num(r.elapsed_s), ws: num(r.ws_mb), cpu: num(r.cpu_util_pct) }))
    .filter(r => r.t !== null);

  const W = 980, H = 460, L = 70, R = 70, T = 64, B = 54;
  const pw = W - L - R, ph = H - T - B;
  const tMax = 280, wsMax = 7000, cpuMax = 30;
  const x = t => L + (t / tMax) * pw;
  const yWs = v => T + ph - (v / wsMax) * ph;
  const yCpu = v => T + ph - (Math.min(v, cpuMax) / cpuMax) * ph;

  let body = '';
  for (let i = 0; i <= 7; i++) {
    const v = (wsMax / 7) * i;
    body += `<line x1="${L}" y1="${yWs(v)}" x2="${L + pw}" y2="${yWs(v)}" stroke="#e6e6e6"/>`;
    body += `<text x="${L - 8}" y="${yWs(v) + 4}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#444">${v.toFixed(0)}</text>`;
    const c = (cpuMax / 7) * i;
    body += `<text x="${L + pw + 8}" y="${yCpu(c) + 4}" text-anchor="start" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#8a4b00">${c.toFixed(0)}</text>`;
  }
  for (let t = 0; t <= tMax; t += 40) {
    body += `<line x1="${x(t)}" y1="${T}" x2="${x(t)}" y2="${T + ph}" stroke="#f0f0f0"/>`;
    body += `<text x="${x(t)}" y="${T + ph + 16}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#444">${t}</text>`;
  }
  body += `<line x1="${L}" y1="${T + ph}" x2="${L + pw}" y2="${T + ph}" stroke="#333" stroke-width="1.2"/>`;
  body += `<line x1="${L}" y1="${T}" x2="${L}" y2="${T + ph}" stroke="#333" stroke-width="1.2"/>`;
  body += `<text x="${L + pw / 2}" y="${T + ph + 38}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#333">Vreme od pokretanja procesa (s)</text>`;
  body += `<text x="18" y="${T + ph / 2}" text-anchor="middle" transform="rotate(-90 18 ${T + ph / 2})" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#1565c0">Working set (MB)</text>`;
  body += `<text x="${W - 18}" y="${T + ph / 2}" text-anchor="middle" transform="rotate(90 ${W - 18} ${T + ph / 2})" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#ef6c00">CPU % (sistem, 48 LP)</text>`;

  const markers = [
    { t: 114.2, label: 'Bootstrap Startup 114s' },
    { t: 147.3, label: 'Tier0 start 147s' },
    { t: 212.5, label: 'Tier0 done 213s' },
    { t: 271.3, label: 'MENI 271s' }
  ];
  markers.forEach((m, i) => {
    body += `<line x1="${x(m.t)}" y1="${T}" x2="${x(m.t)}" y2="${T + ph}" stroke="#546e7a" stroke-dasharray="4,3" stroke-width="1"/>`;
    const anchor = i === markers.length - 1 ? 'end' : 'start';
    const tx = anchor === 'end' ? x(m.t) - 4 : x(m.t) + 4;
    body += `<text x="${tx}" y="${T + 12 + i * 12}" text-anchor="${anchor}" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="#37474f">${esc(m.label)}</text>`;
  });

  const wsPath = rows.map((r, i) => `${i ? 'L' : 'M'}${x(r.t).toFixed(1)},${yWs(r.ws).toFixed(1)}`).join(' ');
  body += `<path d="${wsPath}" fill="none" stroke="#1565c0" stroke-width="2.4"/>`;
  rows.forEach(r => { body += `<circle cx="${x(r.t).toFixed(1)}" cy="${yWs(r.ws).toFixed(1)}" r="3" fill="#1565c0"/>`; });

  const cpuPath = rows.filter(r => r.cpu !== null).map((r, i) => `${i ? 'L' : 'M'}${x(r.t).toFixed(1)},${yCpu(r.cpu).toFixed(1)}`).join(' ');
  body += `<path d="${cpuPath}" fill="none" stroke="#ef6c00" stroke-width="2"/>`;

  body += `<rect x="${L + 8}" y="${T + ph - 34}" width="14" height="3" fill="#1565c0"/><text x="${L + 26}" y="${T + ph - 29}" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#333">Working set (MB)</text>`;
  body += `<rect x="${L + 148}" y="${T + ph - 34}" width="14" height="3" fill="#ef6c00"/><text x="${L + 166}" y="${T + ph - 29}" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#333">CPU % (sistem)</text>`;

  write('client_full_boot_timeline.svg', svgDoc(W, H,
    'Ferrite offline boot pod SDE (-hsw, Medal sloj isključen) — memorija i CPU kroz vreme',
    'Izvor: PHASE3_CLIENT_SAMPLES_hsw_opt_nomedal_full.csv (21:03 pokretanje; meni dostignut u 271.3 s)',
    body));
})();

// ---------- Charts 2 & 3: per-logical-processor profile ----------
(function () {
  const file = path.join(base, 'PHASE3_CLIENT_PERLP_CPU_hsw_opt_nomedal_perlp.csv');
  if (!fs.existsSync(file)) { console.log('skip per-LP charts: missing', file); return; }
  const rows = parseCsv(fs.readFileSync(file, 'utf8'))
    .map(r => ({ sample: num(r.sample), t: num(r.elapsed_s), inst: num(r.instance), pct: num(r.pct) }))
    .filter(r => r.inst !== null && r.pct !== null);
  if (!rows.length) { console.log('skip per-LP charts: empty'); return; }

  const samples = [...new Set(rows.map(r => r.sample))].sort((a, b) => a - b);
  const lps = [...new Set(rows.map(r => r.inst))].sort((a, b) => a - b);
  const sampleT = {};
  rows.forEach(r => { sampleT[r.sample] = r.t; });
  const grid = {};
  rows.forEach(r => { (grid[r.inst] = grid[r.inst] || {})[r.sample] = r.pct; });

  // Heatmap: rows = LPs, columns = samples
  const cw = 12, ch = 9, mL = 46, mT = 84, mR = 24, mB = 54;
  const W = mL + samples.length * cw + mR;
  const H = mT + lps.length * ch + mB;
  function color(p) {
    if (p === null || p === undefined) return '#fafafa';
    const v = Math.max(0, Math.min(1, p / 18));
    const r = Math.round(255 - v * (255 - 183));
    const g = Math.round(247 - v * (247 - 28));
    const b = Math.round(224 - v * (224 - 28));
    return `rgb(${r},${g},${b})`;
  }
  let body = '';
  lps.forEach((lp, ri) => {
    const y = mT + ri * ch;
    body += `<text x="${mL - 6}" y="${y + ch - 2}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="8.5" fill="#444">${lp}</text>`;
    samples.forEach((s, ci) => {
      const p = grid[lp][s];
      body += `<rect x="${mL + ci * cw}" y="${y}" width="${cw - 1}" height="${ch - 1}" fill="${color(p)}"><title>LP ${lp} @ ${sampleT[s]}s: ${p}%</title></rect>`;
    });
  });
  // x-axis time ticks
  const step = Math.max(1, Math.ceil(samples.length / 12));
  samples.forEach((s, ci) => {
    if (ci % step === 0) {
      body += `<text x="${mL + ci * cw + cw / 2}" y="${mT + lps.length * ch + 14}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9" fill="#444">${sampleT[s]}</text>`;
    }
  });
  body += `<text x="${mL + samples.length * cw / 2}" y="${H - 12}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">Vreme od pokretanja procesa (s)</text>`;
  body += `<text x="14" y="${mT + lps.length * ch / 2}" text-anchor="middle" transform="rotate(-90 14 ${mT + lps.length * ch / 2})" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">Logički procesor (LP)</text>`;
  // legend
  const lx = mL, ly = 58;
  for (let i = 0; i <= 9; i++) {
    const p = i * 2;
    body += `<rect x="${lx + i * 22}" y="${ly}" width="20" height="10" fill="${color(p)}"/>`;
  }
  body += `<text x="${lx}" y="${ly + 23}" font-family="Segoe UI,Arial,sans-serif" font-size="9.5" fill="#444">0%</text>`;
  body += `<text x="${lx + 9 * 22 + 20}" y="${ly + 23}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="9.5" fill="#444">≥18% po LP</text>`;

  write('client_perlp_boot_heatmap.svg', svgDoc(W, H,
    'Ferrite offline boot pod SDE — iskorišćenost svakog od 48 logičkih procesora kroz vreme',
    'Izvor: PHASE3_CLIENT_PERLP_CPU_hsw_opt_nomedal_perlp.csv (uzorak ~1 s po ćeliji)',
    body));

  // Bar chart: avg / max per LP
  const stats = lps.map(lp => {
    const vals = samples.map(s => grid[lp][s]).filter(v => v !== undefined);
    const avg = vals.reduce((a, b) => a + b, 0) / vals.length;
    const mx = Math.max(...vals);
    return { lp, avg, mx };
  });
  fs.writeFileSync(path.join(base, 'PHASE3_CLIENT_PERLP_SUMMARY.csv'),
    'instance,avg_pct,max_pct,samples\n' +
    stats.map(s => `${s.lp},${s.avg.toFixed(2)},${s.mx.toFixed(2)},${samples.length}`).join('\n') + '\n');

  const W2 = 1000, H2 = 380, L2 = 60, R2 = 24, T2 = 70, B2 = 50;
  const pw2 = W2 - L2 - R2, ph2 = H2 - T2 - B2;
  const yMax = Math.max(5, Math.ceil(Math.max(...stats.map(s => s.mx)) / 5) * 5);
  const bw = pw2 / lps.length;
  let b2 = '';
  for (let i = 0; i <= 5; i++) {
    const v = (yMax / 5) * i;
    const y = T2 + ph2 - (v / yMax) * ph2;
    b2 += `<line x1="${L2}" y1="${y}" x2="${L2 + pw2}" y2="${y}" stroke="#e6e6e6"/>`;
    b2 += `<text x="${L2 - 8}" y="${y + 4}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#444">${v.toFixed(0)}%</text>`;
  }
  stats.forEach((s, i) => {
    const bx = L2 + i * bw;
    const h1 = (s.mx / yMax) * ph2;
    const h2 = (s.avg / yMax) * ph2;
    b2 += `<rect x="${bx + 2}" y="${T2 + ph2 - h1}" width="${bw - 4}" height="${h1}" fill="#ffb74d"><title>LP ${s.lp} max ${s.mx.toFixed(1)}%</title></rect>`;
    b2 += `<rect x="${bx + 2}" y="${T2 + ph2 - h2}" width="${bw - 4}" height="${h2}" fill="#1565c0"><title>LP ${s.lp} avg ${s.avg.toFixed(1)}%</title></rect>`;
    if (i % 2 === 0) b2 += `<text x="${bx + bw / 2}" y="${T2 + ph2 + 14}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="8.5" fill="#444">${s.lp}</text>`;
  });
  b2 += `<line x1="${L2}" y1="${T2 + ph2}" x2="${L2 + pw2}" y2="${T2 + ph2}" stroke="#333" stroke-width="1.2"/>`;
  b2 += `<text x="${L2 + pw2 / 2}" y="${H2 - 10}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">Logički procesor (LP)</text>`;
  b2 += `<text x="16" y="${T2 + ph2 / 2}" text-anchor="middle" transform="rotate(-90 16 ${T2 + ph2 / 2})" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">CPU % po LP</text>`;
  b2 += `<rect x="${L2 + 10}" y="${T2 + 6}" width="14" height="10" fill="#1565c0"/><text x="${L2 + 28}" y="${T2 + 15}" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#333">prosek kroz boot</text>`;
  b2 += `<rect x="${L2 + 150}" y="${T2 + 6}" width="14" height="10" fill="#ffb74d"/><text x="${L2 + 168}" y="${T2 + 15}" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#333">maksimum zabeležen</text>`;

  write('client_perlp_boot_profile.svg', svgDoc(W2, H2,
    'Ferrite offline boot pod SDE — prosečan i maksimalan CPU % po logičkom procesoru',
    'Izvor: PHASE3_CLIENT_PERLP_CPU_hsw_opt_nomedal_perlp.csv',
    b2));
})();
