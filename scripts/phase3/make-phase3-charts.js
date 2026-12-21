// Generates Phase 3 SVG charts into PHASE3_CHARTS/
// Reads PHASE3_PERFORMANCE_RESULTS.csv, PHASE3_SUPPLEMENT_RESULTS.csv,
// PHASE3_CPU_PER_LOGICAL.csv, and PERFORMANCE_RESULTS.csv (Phase 2 baseline).
// usage: node make-phase3-charts.js [baseDir]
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
      if (c === '"') { if (text[i+1] === '"') { field += '"'; i++; } else inQ = false; }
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

const p3 = parseCsv(fs.readFileSync(path.join(base, 'PHASE3_PERFORMANCE_RESULTS.csv'), 'utf8'));
const p3sup = parseCsv(fs.readFileSync(path.join(base, 'PHASE3_SUPPLEMENT_RESULTS.csv'), 'utf8'));
const p3cpu = parseCsv(fs.readFileSync(path.join(base, 'PHASE3_CPU_PER_LOGICAL.csv'), 'utf8'));
const all = [...p3, ...p3sup];
const num = v => { const n = Number(v); return isFinite(n) && v !== '' ? n : null; };
const avg = arr => arr.length ? arr.reduce((a, b) => a + b, 0) / arr.length : 0;
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const write = (name, content) => { fs.writeFileSync(path.join(outDir, name), content); console.log('wrote', name); };

const C = {
  native: '#2e7d32',
  sde: '#c62828',
  blue: '#1565c0',
  purple: '#6a1b9a',
  orange: '#ef6c00',
  teal: '#00838f',
  gray: '#546e7a',
  bg: '#ffffff'
};

function svgDoc(W, H, title, subtitle, body) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">
<rect width="100%" height="100%" fill="${C.bg}"/>
<text x="${W/2}" y="26" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="16" font-weight="bold" fill="#1a1a1a">${esc(title)}</text>
${subtitle ? `<text x="${W/2}" y="44" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#555">${esc(subtitle)}</text>` : ''}
${body}
</svg>`;
}

function axesLinear(x, y, w, h, yMax, yLabel, ticks = 5) {
  let s = `<line x1="${x}" y1="${y}" x2="${x}" y2="${y+h}" stroke="#333" stroke-width="1.2"/>`;
  s += `<line x1="${x}" y1="${y+h}" x2="${x+w}" y2="${y+h}" stroke="#333" stroke-width="1.2"/>`;
  for (let i = 0; i <= ticks; i++) {
    const v = yMax * i / ticks;
    const yy = y + h - h * i / ticks;
    s += `<line x1="${x-4}" y1="${yy}" x2="${x+w}" y2="${yy}" stroke="#e0e0e0"/>`;
    const lbl = v >= 1000 ? v.toFixed(0) : v >= 10 ? v.toFixed(1) : v.toFixed(2);
    s += `<text x="${x-8}" y="${yy+4}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" fill="#333">${lbl}</text>`;
  }
  s += `<text transform="translate(18 ${y+h/2}) rotate(-90)" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#222">${esc(yLabel)}</text>`;
  return s;
}

function legend(items, x, y, step = 185) {
  return items.map((it, i) =>
    `<rect x="${x + i*step}" y="${y}" width="12" height="12" fill="${it.color}" rx="2"/>` +
    `<text x="${x + 17 + i*step}" y="${y+10}" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#222">${esc(it.label)}</text>`
  ).join('');
}

// 1) avx2mix config matrix (QPC loop ms, avg of 3 reps)
{
  const data = all.filter(r => r.experiment === 'avx2mix_config_matrix');
  const groups = [...new Set(data.map(r => r.config.replace(/ rep\d+$/, '')))];
  const loopAvgs = groups.map(g => avg(data.filter(r => r.config.replace(/ rep\d+$/, '') === g).map(r => num(r.loop_ms)).filter(x => x !== null)));
  const W = 940, H = 430, x0 = 75, y0 = 66, pw = 830, ph = 240;
  const yMax = 600;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'QPC loop time (ms, lower is faster)', 6);
  const bw = pw / groups.length;
  loopAvgs.forEach((v, i) => {
    const h = ph * v / yMax;
    const bx = x0 + i * bw + bw * 0.16;
    const color = groups[i] === 'hsw+sync0+chip_disable' ? C.native : (groups[i] === 'future(default)' ? C.sde : C.blue);
    b += `<rect x="${bx}" y="${y0+ph-h}" width="${bw*0.68}" height="${h}" fill="${color}" rx="2"/>`;
    b += `<text x="${bx+bw*0.34}" y="${y0+ph-h-6}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" font-weight="bold" fill="#222">${v.toFixed(1)}</text>`;
    b += `<text x="${bx+bw*0.34}" y="${y0+ph+16}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="#333" transform="rotate(-24 ${bx+bw*0.34} ${y0+ph+16})">${esc(groups[i])}</text>`;
  });
  b += `<text x="${W/2}" y="${H-16}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#555">Spread across all 7 valid configs is only 9.2 ms (1.8%) — SDE flags cannot remove Pin/emulation tax. (-fma_style sloppy rejected, exit 255.)</text>`;
  write('avx2mix_config_matrix.svg', svgDoc(W, H, 'Phase 3: SDE Configuration Matrix — avx2mix (500k iters)', 'Mixed AVX2 + FMA + BMI1 + BMI2 workload; avg of 3 reps; green = fastest, red = default', b));
}

// 2) Pin tax vs AVX2 emulation tax (50M single-instruction loop, startup subtracted)
{
  const startup = {};
  for (const k of ['ret42_native', 'ret42_sde_hsw_tuned']) {
    const vals = all.filter(r => r.experiment === 'pin_vs_emulation_tax' && r.config.startsWith(k + ' ')).map(r => num(r.elapsed_ms)).filter(x => x !== null);
    startup[k] = avg(vals);
  }
  const cases = [
    { label: 'AVX1 native (Ivy Bridge)', key: 'avx1_50m_native', base: startup.ret42_native, color: C.native },
    { label: 'AVX1 under SDE (Pin tax only)', key: 'avx1_50m_sde_hsw_tuned', base: startup.ret42_sde_hsw_tuned, color: C.orange },
    { label: 'AVX2 under SDE (Pin + emulation)', key: 'avx2_50m_sde_hsw_tuned', base: startup.ret42_sde_hsw_tuned, color: C.sde }
  ].map(c => {
    const proc = avg(all.filter(r => r.experiment === 'pin_vs_emulation_tax_50m' && r.config.startsWith(c.key + ' ')).map(r => num(r.elapsed_ms)).filter(x => x !== null));
    return { ...c, proc, net: Math.max(0, proc - c.base) };
  });
  const W = 820, H = 410, x0 = 85, y0 = 66, pw = 690, ph = 240;
  const yMax = 2200;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'Net loop time (ms, startup subtracted)', 5);
  const bw = pw / cases.length;
  cases.forEach((c, i) => {
    const h = ph * c.net / yMax;
    const bx = x0 + i * bw + bw * 0.22;
    b += `<rect x="${bx}" y="${y0+ph-h}" width="${bw*0.56}" height="${h}" fill="${c.color}" rx="2"/>`;
    const mult = cases[0].net > 0 ? ` (${(c.net / cases[0].net).toFixed(1)}×)` : '';
    b += `<text x="${bx+bw*0.28}" y="${y0+ph-h-7}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" font-weight="bold" fill="#222">${c.net.toFixed(1)} ms${mult}</text>`;
    b += `<text x="${bx+bw*0.28}" y="${y0+ph+18}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">${esc(c.label)}</text>`;
    b += `<text x="${bx+bw*0.28}" y="${y0+ph+34}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9.5" fill="#666">total=${c.proc.toFixed(1)} ms, startup≈${c.base.toFixed(1)} ms</text>`;
  });
  const emuPct = cases[2].net > 0 ? ((cases[2].net - cases[1].net) / cases[2].net * 100).toFixed(1) : '0';
  b += `<text x="${W/2}" y="${H-16}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#555">Pure AVX2 emulation adds ~${(cases[2].net - cases[1].net).toFixed(0)} ms (${emuPct}% of AVX2 loop time); Pin alone adds ~${(cases[1].net - cases[0].net).toFixed(0)} ms on native AVX1.</text>`;
  write('pin_vs_emulation_tax.svg', svgDoc(W, H, 'Phase 3: Pin DBT Tax vs AVX2 Emulation Tax (50M iters)', 't-loop-avx1 / t-loop-avx2; SDE -hsw -sync_avx512_state 0 -chip_check_disable 1; startup from t-ret42', b));
}

// 3) Memory bandwidth: scalar byte membench vs 64-bit QWORD membench64 (native vs SDE)
{
  const threads = [1, 4, 8, 12, 24, 48];
  const getSeries = (exp, method) => threads.map(t => {
    const vals = all.filter(r => r.experiment === exp && r.method === method && num(r.threads) === t).map(r => num(r.gb_per_s)).filter(x => x !== null);
    return avg(vals);
  });
  const sByteNat = getSeries('membench_scaling', 'native');
  const sByteSde = getSeries('membench_scaling', 'intel_sde_10.17.0');
  const s64Nat = getSeries('membench64_scaling', 'native');
  const s64Sde = getSeries('membench64_scaling', 'intel_sde_10.17.0');
  const W = 880, H = 450, x0 = 75, y0 = 68, pw = 760, ph = 270;
  const yMax = 26;
  const px = i => x0 + (pw * i / (threads.length - 1));
  const py = v => y0 + ph - ph * v / yMax;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'Aggregate throughput (GB/s)', 5);
  threads.forEach((t, i) => {
    const x = px(i);
    b += `<line x1="${x}" y1="${y0}" x2="${x}" y2="${y0+ph}" stroke="#f0f0f0"/>`;
    b += `<text x="${x}" y="${y0+ph+18}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">${t}t</text>`;
  });
  b += `<text x="${x0+pw/2}" y="${y0+ph+38}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#222">Threads (first-touch per thread; 4 MB/t scalar, 8 MB/t QWORD)</text>`;
  const plot = (vals, color, dash = '') => {
    const pts = vals.map((v, i) => `${px(i)},${py(v)}`).join(' ');
    let s = `<polyline fill="none" stroke="${color}" stroke-width="2.5" ${dash ? `stroke-dasharray="${dash}"` : ''} points="${pts}"/>`;
    vals.forEach((v, i) => { s += `<circle cx="${px(i)}" cy="${py(v)}" r="4" fill="${color}"/>`; });
    return s;
  };
  b += plot(s64Nat, C.native);
  b += plot(sByteNat, C.teal, '6,4');
  b += plot(s64Sde, C.orange);
  b += plot(sByteSde, C.sde, '6,4');
  b += legend([
    { label: 'QWORD 64b native', color: C.native },
    { label: 'Scalar byte native', color: C.teal },
    { label: 'QWORD 64b SDE', color: C.orange },
    { label: 'Scalar byte SDE', color: C.sde }
  ], x0, H - 32, 185);
  write('memory_bandwidth_scaling.svg', svgDoc(W, H, 'Phase 3: Memory Bandwidth — Scalar Byte vs 64-bit QWORD', 'At 48t under SDE, QWORD achieves ~4.05 GB/s vs ~0.45 GB/s scalar (9×) — Pin instruction overhead dominates', b));
}

// 4) Multithread scaling: 5M iters/thread (Phase 3) vs 40M iters/thread discovery
{
  const threads = [1, 2, 4, 8, 12, 24, 48];
  const nat5 = threads.map(t => avg(all.filter(r => r.experiment === 'mt_scaling_phase3' && r.method === 'native' && num(r.threads) === t).map(r => num(r.ops_per_sec) / 1e9)));
  const sde5 = threads.map(t => avg(all.filter(r => r.experiment === 'mt_scaling_phase3' && r.method === 'intel_sde_10.17.0' && num(r.threads) === t).map(r => num(r.ops_per_sec) / 1e9)));
  const W = 880, H = 450, x0 = 75, y0 = 68, pw = 760, ph = 270;
  const yMax = 15;
  const px = i => x0 + (pw * i / (threads.length - 1));
  const py = v => y0 + ph - ph * v / yMax;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'Loop throughput (Billion ops/sec)', 5);
  threads.forEach((t, i) => {
    const x = px(i);
    b += `<line x1="${x}" y1="${y0}" x2="${x}" y2="${y0+ph}" stroke="#f0f0f0"/>`;
    b += `<text x="${x}" y="${y0+ph+18}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#333">${t}t</text>`;
  });
  b += `<text x="${x0+pw/2}" y="${y0+ph+38}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11.5" fill="#222">Threads (xorshift64 scalar loop, event-synchronized start)</text>`;
  const plot = (vals, color) => {
    let s = `<polyline fill="none" stroke="${color}" stroke-width="2.5" points="${vals.map((v, i) => `${px(i)},${py(v)}`).join(' ')}"/>`;
    vals.forEach((v, i) => { s += `<circle cx="${px(i)}" cy="${py(v)}" r="4" fill="${color}"/>`; });
    return s;
  };
  b += plot(nat5, C.native);
  b += plot(sde5, C.sde);
  // Highlight 40M/thread discovery points (measured separately)
  const pt48Nat40 = 13.549;
  const pt48Sde40 = 4.713;
  const pt48SdeCC = 2.632;
  b += `<circle cx="${px(6)}" cy="${py(pt48Sde40)}" r="6" fill="${C.blue}" stroke="#fff" stroke-width="1.5"/>`;
  b += `<text x="${px(6)-10}" y="${py(pt48Sde40)-10}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10.5" font-weight="bold" fill="${C.blue}">40M/t SDE: 4.71 B/s (17.1× vs 1t)</text>`;
  b += `<circle cx="${px(6)}" cy="${py(pt48SdeCC)}" r="5" fill="${C.purple}" stroke="#fff" stroke-width="1.2"/>`;
  b += `<text x="${px(6)-10}" y="${py(pt48SdeCC)-8}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="9.5" fill="${C.purple}">40M/t SDE -concurrent_callbacks 1: 2.63 B/s</text>`;
  b += `<text x="${px(6)-8}" y="${py(nat5[6])+16}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="${C.native}">5M/t: ${nat5[6].toFixed(2)} | 40M/t: ${pt48Nat40.toFixed(2)} B/s</text>`;
  b += `<text x="${px(6)-8}" y="${py(sde5[6])-8}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="${C.sde}">5M/t SDE: ${sde5[6].toFixed(2)} B/s (4.6×)</text>`;
  b += legend([
    { label: 'Native 5M/t', color: C.native },
    { label: 'SDE hsw tuned 5M/t', color: C.sde },
    { label: 'SDE hsw tuned 40M/t', color: C.blue },
    { label: 'SDE -concurrent_callbacks 1', color: C.purple }
  ], x0, H - 30, 195);
  write('mt_scaling_5m_vs_40m.svg', svgDoc(W, H, 'Phase 3: Multithread Scaling — Short (5M/t) vs Steady-State (40M/t)', '5M/t was dominated by ~300–400 ms Pin thread-JIT warmup; at 40M/t SDE scales 17.1× across 48 logical CPUs', b));
}

// 5) Per-logical CPU utilization heatmap/bar chart (sample 2 = peak of 48t SDE mtbench burst)
{
  const s2 = p3cpu.filter(r => r.sample === '2' && /^\d+$/.test(r.instance)).sort((a, b) => Number(a.instance) - Number(b.instance));
  const W = 980, H = 390, x0 = 65, y0 = 68, pw = 880, ph = 230;
  const yMax = 60;
  let b = axesLinear(x0, y0, pw, ph, yMax, '% Processor Time (Sample 2 peak)', 6);
  const bw = pw / s2.length;
  s2.forEach((r, i) => {
    const v = num(r.pct) || 0;
    const h = ph * Math.min(v, yMax) / yMax;
    const color = Number(r.instance) < 24 ? C.blue : C.orange;
    b += `<rect x="${x0 + i*bw + 1}" y="${y0+ph-h}" width="${Math.max(bw-2, 2)}" height="${h}" fill="${color}"/>`;
    if (i % 4 === 0 || i === 23 || i === 47) {
      b += `<text x="${x0 + i*bw + bw/2}" y="${y0+ph+15}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9.5" fill="#333">${r.instance}</text>`;
    }
  });
  // Socket divider
  const mid = x0 + 24 * bw;
  b += `<line x1="${mid}" y1="${y0}" x2="${mid}" y2="${y0+ph}" stroke="#222" stroke-dasharray="4,3" stroke-width="1.2"/>`;
  b += `<text x="${x0 + 12*bw}" y="${y0-8}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" font-weight="bold" fill="${C.blue}">Socket 0 (LP 0–23)</text>`;
  b += `<text x="${x0 + 36*bw}" y="${y0-8}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" font-weight="bold" fill="${C.orange}">Socket 1 (LP 24–47)</text>`;
  const s0avg = avg(s2.slice(0, 24).map(r => num(r.pct)));
  const s1avg = avg(s2.slice(24).map(r => num(r.pct)));
  b += `<text x="${W/2}" y="${H-18}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="11" fill="#444">Total=_total 15.5% (1 s sampling window over 0.75 s burst) | Socket 0 avg: ${s0avg.toFixed(1)}% | Socket 1 avg: ${s1avg.toFixed(1)}% — both sockets actively scheduled by Windows under SDE</text>`;
  write('cpu_per_logical_sde_48t.svg', svgDoc(W, H, 'Phase 3: Per-Logical CPU Utilization During 48t SDE mtbench', 'Get-Counter \\Processor(*)\\% Processor Time — 40M iters/thread burst on dual Xeon E5-2697 v2', b));
}

// 6) Real client bootstrap stage breakdown: Unrestricted vs Socket-0 pinned (from preserved logs)
{
  const stages = [
    { name: 'Bootstrap Tier0', unres: 65.81, s0: 67.51 },
    { name: 'Loading Menu Bg', unres: 5.52, s0: 15.24 },
    { name: 'Loading Items', unres: 11.93, s0: 13.72 },
    { name: 'Bootstrap Config', unres: 9.68, s0: 13.04 },
    { name: 'Loading Engine UI', unres: 11.32, s0: 10.92 },
    { name: 'Manifest Assets', unres: 6.00, s0: 8.66 },
    { name: '[Bootstrap] DONE!', unres: 4.01, s0: 4.64 },
    { name: 'Loading Menu UI', unres: 3.11, s0: 3.12 }
  ];
  const W = 920, H = 430, x0 = 80, y0 = 68, pw = 800, ph = 250;
  const yMax = 75;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'Stage duration (seconds, lower is faster)', 5);
  const gw = pw / stages.length;
  stages.forEach((st, i) => {
    const bw = gw * 0.34;
    const bx1 = x0 + i*gw + gw*0.14;
    const bx2 = bx1 + bw + 3;
    const h1 = ph * st.unres / yMax;
    const h2 = ph * st.s0 / yMax;
    b += `<rect x="${bx1}" y="${y0+ph-h1}" width="${bw}" height="${h1}" fill="${C.blue}" rx="1"/>`;
    b += `<rect x="${bx2}" y="${y0+ph-h2}" width="${bw}" height="${h2}" fill="${C.sde}" rx="1"/>`;
    b += `<text x="${bx1+bw/2}" y="${y0+ph-h1-4}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9" fill="#1a1a1a">${st.unres.toFixed(1)}</text>`;
    b += `<text x="${bx2+bw/2}" y="${y0+ph-h2-4}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9" fill="#1a1a1a">${st.s0.toFixed(1)}</text>`;
    b += `<text x="${x0 + i*gw + gw/2}" y="${y0+ph+16}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="#333" transform="rotate(-18 ${x0 + i*gw + gw/2} ${y0+ph+16})">${esc(st.name)}</text>`;
  });
  b += legend([
    { label: 'Unrestricted 48 LP (total bootstrap 157.74 s)', color: C.blue },
    { label: 'Socket-0 pinned 0xFFFFFF (total bootstrap 191.71 s)', color: C.sde }
  ], x0, H - 28, 330);
  write('client_bootstrap_stages.svg', svgDoc(W, H, 'Phase 3: RustClient.exe Bootstrap Stage Breakdown (SDE -future tuned)', 'Source: preserved offline logs client-2026-12-21_17-40-30.log & 17-45-53.log; Tier0 dominates (41.7%)', b));
}

// 7) Static RustClient.exe vs Dynamic avx2mix ISA distribution
{
  const cats = [
    { name: 'BASE / other host-valid', stat: 94.41, dyn: 80.58 },
    { name: 'AVX1 (native on Ivy)', stat: 5.43, dyn: 5.08 },
    { name: 'AVX2 (emulated)', stat: 0.11, dyn: 4.78 },
    { name: 'BMI2 (emulated)', stat: 0.01, dyn: 4.78 },
    { name: 'BMI1 (emulated)', stat: 0.01, dyn: 2.39 },
    { name: 'FMA (emulated)', stat: 0.01, dyn: 2.39 }
  ];
  const W = 880, H = 420, x0 = 75, y0 = 68, pw = 760, ph = 240;
  // Normalize note: dyn avx2mix percentages sum to ~104%? Wait - exact calc from sde-mix-avx2mix.txt:
  // total = 4,185,174; AVX=212,544 (5.08%), AVX2=200,000 (4.78%), BMI2=200,000 (4.78%), BMI1=100,080 (2.39%), FMA=100,014 (2.39%)
  // remaining (BASE+LONGMODE+SSE+other) = 3,372,536 (80.58%)
  cats[0].dyn = 80.58;
  const yMax = 100;
  let b = axesLinear(x0, y0, pw, ph, yMax, 'Share of instructions (%)', 5);
  const gw = pw / cats.length;
  cats.forEach((ct, i) => {
    const bw = gw * 0.34;
    const bx1 = x0 + i*gw + gw*0.14;
    const bx2 = bx1 + bw + 3;
    const h1 = ph * ct.stat / yMax;
    const h2 = ph * ct.dyn / yMax;
    b += `<rect x="${bx1}" y="${y0+ph-h1}" width="${bw}" height="${h1}" fill="${C.gray}" rx="1"/>`;
    b += `<rect x="${bx2}" y="${y0+ph-h2}" width="${bw}" height="${h2}" fill="${C.orange}" rx="1"/>`;
    b += `<text x="${bx1+bw/2}" y="${y0+ph-h1-4}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9" fill="#333">${ct.stat.toFixed(2)}%</text>`;
    b += `<text x="${bx2+bw/2}" y="${y0+ph-h2-4}" text-anchor="middle" font-family="Segoe UI,Arial,sans-serif" font-size="9" fill="#333">${ct.dyn.toFixed(2)}%</text>`;
    b += `<text x="${x0 + i*gw + gw/2}" y="${y0+ph+16}" text-anchor="end" font-family="Segoe UI,Arial,sans-serif" font-size="10" fill="#333" transform="rotate(-14 ${x0 + i*gw + gw/2} ${y0+ph+16})">${esc(ct.name)}</text>`;
  });
  b += legend([
    { label: 'Static RustClient.exe (XED sweep, 0.13% invalid)', color: C.gray },
    { label: 'Dynamic avx2mix 100k (sde -mix, 14.34% invalid)', color: C.orange }
  ], x0, H - 28, 330);
  write('static_vs_dynamic_isa.svg', svgDoc(W, H, 'Phase 3: Static vs Dynamic Instruction Share Illustration', 'Why static 0.13% invalid does NOT guarantee low runtime emulation cost — hot loops amplify invalid ISA share', b));
}

console.log('Done generating Phase 3 charts in', outDir);
