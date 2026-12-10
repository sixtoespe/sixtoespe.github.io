// ASCII art in the Java game -> SVG art here (hero, villain, weapons, armour)
const WSVG = {
  suit:'<path d="M-16-26Q0-36 16-26L20 10 12 34H-12L-20 10Z" fill="#b91c1c" stroke="#7f1d1d" stroke-width="2"/><path d="M-12 16H12L8 34H-8Z" fill="#fbbf24"/><circle cy="-6" r="7" fill="#e0f7ff" stroke="#fbbf24" stroke-width="2"/><rect x="-26" y="-30" width="12" height="9" rx="2" fill="#7f1d1d"/><rect x="14" y="-30" width="12" height="9" rx="2" fill="#7f1d1d"/><path d="M-20-26L-34-34M-16-26L-30-26M20-26L34-34M16-26L30-26" stroke="#7dd3fc" stroke-width="2"/>',
  claws:'<rect x="-14" y="6" width="28" height="14" rx="5" fill="#374151" stroke="#111827" stroke-width="2"/><path d="M-10 6L-13-30-5 6ZM-3 6L0-36 3 6ZM5 6L13-30 10 6Z" fill="#cbd5e1" stroke="#64748b"/>',
  storm:'<rect x="-3" y="-30" width="6" height="68" rx="2" fill="#5b3a1e"/><path d="M3-30Q30-34 28-10Q18-4 3-8ZM-3-26Q-18-28-17-12Q-10-8-3-12Z" fill="#cbd5e1" stroke="#64748b" stroke-width="2"/><circle cx="16" cy="-18" r="3.5" fill="#60a5fa"/>',
  staff:'<rect x="-2.5" y="-14" width="5" height="62" rx="2" fill="#d4a017"/><circle cy="-24" r="14" fill="none" stroke="#d4a017" stroke-width="4"/><circle cy="-24" r="6" fill="#fb923c" stroke="#fff"/>',
  web:'<rect x="-16" y="-8" width="32" height="26" rx="9" fill="#9ca3af" stroke="#4b5563" stroke-width="2"/><rect x="-7" y="-2" width="14" height="10" rx="3" fill="#1f2937"/><circle cy="-14" r="5" fill="#fff" stroke="#9ca3af"/><path d="M0-19L-12-36M0-19L12-36M-8-30H8" stroke="#fff" stroke-width="1.5" fill="none"/>',
  spear:'<rect x="-2.5" y="-14" width="5" height="62" rx="2" fill="#3b2a1e"/><path d="M0-40L9-14H-9Z" fill="#cbd5e1" stroke="#64748b" stroke-width="2"/><rect x="-5" y="-15" width="10" height="4" fill="#d4a017"/>',
  shield:'<circle r="24" fill="#c1121f" stroke="#fff"/><circle r="18" fill="#fff"/><circle r="13" fill="#c1121f"/><circle r="8.5" fill="#1d4ed8"/><path d="M0-6 2-1.5 7-1.5 3 1.5 4.5 6.5 0 3.5-4.5 6.5-3 1.5-7-1.5-2-1.5z" fill="#fff"/>',
  gaunt:'<rect x="-15" y="-18" width="30" height="34" rx="9" fill="#d4a017" stroke="#7c5a00" stroke-width="2"/><rect x="-15" y="-26" width="8" height="12" rx="4" fill="#b8860b"/><rect x="-3" y="-28" width="8" height="12" rx="4" fill="#b8860b"/><circle cy="0" r="9" fill="#67e8f9" stroke="#fff"/><circle r="4" fill="#fff"/>',
  mjol:'<rect x="-3.5" y="-2" width="7" height="42" rx="2" fill="#7c4a1d"/><rect x="-24" y="-24" width="48" height="26" rx="5" fill="#9ca3af" stroke="#4b5563" stroke-width="2"/><path d="M-24-16H24M-24-8H24" stroke="#6b7280"/><rect x="-3.5" y="30" width="7" height="6" fill="#d4a017"/>'
};
const ASVG = { // drawn over the torso (x 42-98, y 62-135)
  asgard:'<path d="M42 62Q70 52 98 62L92 135H48Z" fill="#94a3b8" stroke="#d4a017" stroke-width="3"/><circle cx="70" cy="88" r="8" fill="#d4a017"/><path d="M48 112H92" stroke="#d4a017" stroke-width="4"/><circle cx="58" cy="76" r="3" fill="#d4a017"/><circle cx="82" cy="76" r="3" fill="#d4a017"/>',
  kinetic:'<path d="M42 62Q70 52 98 62L92 135H48Z" fill="#0b0b10" stroke="#e0e7ff" stroke-width="2"/><path d="M70 64V130M54 80H86M58 108L70 98 82 108" stroke="#e0e7ff" stroke-width="2.5" fill="none"/>',
  kevlar:'<path d="M42 62Q70 52 98 62L92 135H48Z" fill="#4b5d3a" stroke="#2d3a22" stroke-width="3"/><rect x="50" y="94" width="16" height="12" rx="2" fill="#2d3a22"/><rect x="74" y="94" width="16" height="12" rx="2" fill="#2d3a22"/><path d="M48 70L60 62M92 70L80 62" stroke="#1c2414" stroke-width="4"/>',
  mantle:'<path d="M38 64Q70 50 102 64L96 138H44Z" fill="#b91c1c" stroke="#d4a017" stroke-width="3"/><path d="M58 60L70 90 82 60" fill="none" stroke="#d4a017" stroke-width="3"/><circle cx="70" cy="90" r="7" fill="#4ade80" stroke="#d4a017" stroke-width="3"/>',
  adam:'<path d="M38 62Q70 50 102 62L96 135H44Z" fill="#cbd5e1" stroke="#475569" stroke-width="3"/><path d="M44 84H96M46 106H94M70 64V134" stroke="#f59e0b" stroke-width="3" fill="none"/><circle cx="70" cy="92" r="6" fill="#fbbf24" stroke="#fff"/>',
  nano:'<path d="M46 80H94M48 100H92M50 120H90M70 64V134" stroke="#67e8f9" stroke-width="2.5" fill="none"/><circle cx="70" cy="96" r="6" fill="#67e8f9" stroke="#fff"/>',
  weave:'<path d="M42 62Q70 52 98 62L92 135H48Z" fill="#1f2937" stroke="#d4a017" stroke-width="3"/><path d="M56 78l14-8 14 8v16l-14 8-14-8zM56 108l14 8 14-8" fill="none" stroke="#d4a017" stroke-width="3"/><circle cx="70" cy="86" r="4" fill="#d4a017"/>',
  bust:'<path d="M38 62Q70 50 102 62L96 135H44Z" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><circle cx="70" cy="92" r="11" fill="#67e8f9" stroke="#ffd23f" stroke-width="3"/><circle cx="70" cy="92" r="5" fill="#fff"/><circle cx="36" cy="68" r="15" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><circle cx="104" cy="68" r="15" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><path d="M50 122H90" stroke="#ffd23f" stroke-width="4"/>'
};
const eyes = '<circle cx="63" cy="40" r="2.5" fill="#111"/><circle cx="77" cy="40" r="2.5" fill="#111"/>';
const D = { // skin, torso, legs, boots, scale, head extras, chest extras
  cap:{sk:'#f1c8a0',su:'#1d4ed8',lg:'#1e3a8a',bt:'#7f1d1d',sc:1,
    hd:'<path d="M50 40A20 20 0 0 1 90 40Q70 28 50 40Z" fill="#1d4ed8"/><text x="70" y="36" font-size="9" font-weight="900" fill="#fff" text-anchor="middle">A</text>'+eyes+'<path d="M63 50Q70 54 77 50" stroke="#7f1d1d" fill="none"/>',
    ch:'<path d="M48 118H92L90 135H50Z" fill="#fff"/><path d="M52 124H88M52 130H88" stroke="#e23a3a" stroke-width="3"/><text x="70" y="96" font-size="30" fill="#fff" text-anchor="middle">★</text>'},
  hulk:{sk:'#3fa34d',su:'#3fa34d',lg:'#6d28d9',bt:'#3fa34d',sc:1.12,
    hd:'<path d="M50 36Q70 14 90 36Q70 26 50 36Z" fill="#111"/><path d="M58 38l8 3M82 38l-8 3" stroke="#111" stroke-width="3"/>'+eyes.replace(/#111/g,'#fff')+'<path d="M61 52H79" stroke="#14532d" stroke-width="3"/>',
    ch:'<path d="M58 80Q70 90 82 80M70 84V120" stroke="#2b7a38" stroke-width="2" fill="none"/>'},
  spider:{sk:'#dc2626',su:'#dc2626',lg:'#1d4ed8',bt:'#991b1b',sc:1,
    hd:'<path d="M70 18V58M52 30Q70 36 88 30M50 42Q70 48 90 42" stroke="#7f1d1d" fill="none"/><path d="M56 36Q62 30 67 40Q62 44 56 36ZM84 36Q78 30 73 40Q78 44 84 36Z" fill="#fff" stroke="#111" stroke-width="2"/>',
    ch:'<path d="M70 62V135M46 80Q70 92 94 80M48 104Q70 114 92 104" stroke="#7f1d1d" fill="none"/><path d="M70 84l-8-8M70 84l8-8M70 84l-9 4M70 84l9 4M70 84v14" stroke="#111" stroke-width="3"/>'},
  skull:{sk:'#b91c1c',su:'#1f2937',lg:'#111827',bt:'#000',sc:1,
    hd:'<path d="M48 26L70 14 92 26 90 32Q70 24 50 32Z" fill="#111827"/><ellipse cx="62" cy="40" rx="4" ry="5" fill="#000"/><ellipse cx="78" cy="40" rx="4" ry="5" fill="#000"/><path d="M68 48l2 4 2-4zM58 56H82M62 54v4M70 54v4M78 54v4" stroke="#000" fill="#000"/>',
    ch:'<path d="M48 110H92" stroke="#facc15" stroke-width="4"/><circle cx="70" cy="110" r="4" fill="#facc15"/><circle cx="62" cy="84" r="2.5" fill="#facc15"/><circle cx="78" cy="84" r="2.5" fill="#facc15"/><path d="M70 62V108" stroke="#374151"/>'},
  thanos:{sk:'#8b5cf6',su:'#c28e0e',lg:'#4c1d95',bt:'#78350f',sc:1.2,
    hd:'<path d="M50 34Q70 8 90 34Q70 24 50 34Z" fill="#d4a017"/><path d="M58 39l8 3M82 39l-8 3" stroke="#2e1065" stroke-width="3"/>'+eyes.replace(/#111/g,'#fde68a')+'<path d="M66 54Q70 58 74 54M70 48V52" stroke="#2e1065" fill="none"/>',
    ch:'<path d="M44 62Q70 54 96 62L92 78Q70 70 48 78Z" fill="#7c3aed"/><circle cx="70" cy="100" r="7" fill="#f43f5e" stroke="#fde68a" stroke-width="2"/>'},
  loki:{sk:'#e8d5c0',su:'#15803d',lg:'#14532d',bt:'#111',sc:1,
    hd:'<path d="M50 38Q50 16 70 16Q90 16 90 38Q80 26 70 28Q60 26 50 38Z" fill="#111"/><path d="M52 24Q38 12 40 -2Q48 8 56 16ZM88 24Q102 12 100 -2Q92 8 84 16Z" fill="#facc15" stroke="#a16207"/><path d="M54 26H86" stroke="#facc15" stroke-width="4"/>'+eyes+'<path d="M64 51Q70 54 76 51" stroke="#7f1d1d" fill="none"/>',
    ch:'<path d="M70 62V135M52 70L88 128M88 70L52 128" stroke="#facc15" stroke-width="2.5"/><path d="M48 118H92" stroke="#facc15" stroke-width="4"/>'},
  iron:{sk:'#c1121f',su:'#b91c1c',lg:'#b91c1c',bt:'#facc15',sc:1,
    hd:'<path d="M50 38Q50 16 70 16Q90 16 90 38Q90 56 70 58Q50 56 50 38Z" fill="#b91c1c" stroke="#facc15" stroke-width="2"/><path d="M58 42Q70 38 82 42L78 52Q70 56 62 52Z" fill="#facc15"/><path d="M60 38H68M72 38H80" stroke="#e0f7ff" stroke-width="3"/>',
    ch:'<circle cx="70" cy="92" r="9" fill="#e0f7ff" stroke="#facc15" stroke-width="2"/><path d="M50 112H90M52 122H88" stroke="#facc15" stroke-width="4"/>'},
  thor:{sk:'#f1c8a0',su:'#4b5563',lg:'#1f2937',bt:'#3b2a1a',sc:1.05,
    hd:'<path d="M48 40Q48 14 70 14Q92 14 92 40Q84 24 70 26Q56 24 48 40Z" fill="#f2c94c"/><path d="M52 40Q50 62 58 60M88 40Q90 62 82 60" fill="#f2c94c"/><path d="M62 54Q70 62 78 54Q70 66 62 54Z" fill="#f2c94c"/>'+eyes.replace(/#111/g,'#2563eb'),
    ch:'<circle cx="60" cy="86" r="6" fill="#cbd5e1"/><circle cx="80" cy="86" r="6" fill="#cbd5e1"/><circle cx="70" cy="104" r="6" fill="#cbd5e1"/><path d="M46 62L40 120H52Z" fill="#c1121f"/>'},
  panther:{sk:'#111827',su:'#111827',lg:'#0b0f1a',bt:'#000',sc:1,
    hd:'<path d="M52 30L56 10 66 24ZM88 30L84 10 74 24Z" fill="#111827"/><path d="M50 36Q70 20 90 36Q92 52 70 58Q48 52 50 36Z" fill="#111827"/><path d="M58 40L68 44M82 40L72 44" stroke="#fff" stroke-width="3"/>',
    ch:'<path d="M70 62V135M50 96Q70 104 90 96" stroke="#cbd5e1" stroke-width="2" fill="none"/><path d="M54 64L58 74 62 66 66 76 70 66 74 76 78 66 82 74 86 64" stroke="#cbd5e1" fill="none"/>'},
  strange:{sk:'#e3b894',su:'#1d4ed8',lg:'#1e293b',bt:'#3b2a1a',sc:1,
    hd:'<path d="M50 38Q50 16 70 16Q90 16 90 38Q80 26 70 28Q60 26 50 38Z" fill="#1c1917"/><path d="M52 34L50 44M88 34L90 44" stroke="#d1d5db" stroke-width="3"/><path d="M64 54Q70 60 76 54L70 64Z" fill="#1c1917"/>'+eyes,
    ch:'<circle cx="70" cy="90" r="6" fill="#4ade80" stroke="#facc15" stroke-width="2"/><path d="M44 62L38 134H52ZM96 62L102 134H88Z" fill="#b91c1c"/>'},
  marvel:{sk:'#f1c8a0',su:'#1d4ed8',lg:'#1d4ed8',bt:'#b91c1c',sc:1,
    hd:'<path d="M48 40Q48 14 70 14Q92 14 92 40Q84 22 70 24Q56 22 48 40Z" fill="#f2c94c"/><path d="M52 40Q50 56 56 58M88 40Q90 56 84 58" fill="#f2c94c"/>'+eyes+'<path d="M64 52Q70 56 76 52" stroke="#b91c1c" fill="none"/>',
    ch:'<path d="M46 110H94L92 135H48Z" fill="#dc2626"/><text x="70" y="98" font-size="26" fill="#facc15" text-anchor="middle">★</text><path d="M46 70L94 120" stroke="#facc15" stroke-width="4"/>'},
  ultron:{sk:'#9ca3af',su:'#9ca3af',lg:'#6b7280',bt:'#4b5563',sc:1.12,
    hd:'<rect x="52" y="22" width="36" height="34" rx="8" fill="#cbd5e1" stroke="#475569" stroke-width="2"/><rect x="58" y="34" width="10" height="5" fill="#ef4444"/><rect x="72" y="34" width="10" height="5" fill="#ef4444"/><path d="M60 48H80M64 46V52M70 46V52M76 46V52" stroke="#334155" stroke-width="2"/>',
    ch:'<circle cx="70" cy="92" r="9" fill="#ef4444" stroke="#334155" stroke-width="2"/><path d="M48 112H92M50 122H90" stroke="#475569" stroke-width="3"/>'},
  hela:{sk:'#e5e7eb',su:'#111827',lg:'#0b0f1a',bt:'#000',sc:1,
    hd:'<path d="M50 38Q50 18 70 18Q90 18 90 38Q92 70 82 66L80 38H60L58 66Q48 70 50 38Z" fill="#0b0f1a"/><path d="M56 22L48 -2M64 18L62 -8M76 18L78 -8M84 22L92 -2M60 20L50 10M80 20L90 10" stroke="#14532d" stroke-width="3" fill="none"/>'+eyes.replace(/#111/g,'#22c55e'),
    ch:'<path d="M70 62V135" stroke="#22c55e" stroke-width="2"/><path d="M44 62L36 134H52Z" fill="#14532d"/>'},
  goblin:{sk:'#65a30d',su:'#7e22ce',lg:'#581c87',bt:'#3b2a1a',sc:1,
    hd:'<path d="M50 36L30 30 50 44ZM90 36L110 30 90 44Z" fill="#65a30d"/><path d="M50 34Q50 16 70 16Q90 16 90 34Q80 26 70 28Q60 26 50 34Z" fill="#7e22ce"/><circle cx="62" cy="40" r="3" fill="#facc15"/><circle cx="78" cy="40" r="3" fill="#facc15"/><path d="M60 52Q70 60 80 52" stroke="#111" fill="#fff"/>',
    ch:'<rect x="60" y="82" width="20" height="20" rx="4" fill="#ea580c"/><path d="M48 112H92" stroke="#3b2a1a" stroke-width="4"/>'},
  kill:{sk:'#6b4423',su:'#111827',lg:'#0b0f1a',bt:'#000',sc:1,
    hd:'<circle cx="54" cy="24" r="5" fill="#111"/><circle cx="64" cy="19" r="5" fill="#111"/><circle cx="76" cy="19" r="5" fill="#111"/><circle cx="86" cy="24" r="5" fill="#111"/><path d="M52 30Q70 20 88 30Q80 28 70 28Q60 28 52 30Z" fill="#111"/>'+eyes+'<path d="M64 56Q70 60 76 56" stroke="#111" fill="#111"/>',
    ch:'<path d="M54 66Q70 78 86 66" stroke="#facc15" stroke-width="4" fill="none"/><path d="M70 66V135" stroke="#facc15" stroke-width="2"/>'},
  venom:{sk:'#0b0b10',su:'#0b0b10',lg:'#0b0b10',bt:'#000',sc:1.12,
    hd:'<path d="M54 30L66 40 56 44ZM86 30L74 40 84 44Z" fill="#fff"/><path d="M56 54Q70 66 84 54L82 52Q70 58 58 52Z" fill="#fff"/><path d="M66 58L70 72 74 58Z" fill="#dc2626"/>',
    ch:'<path d="M54 80Q70 88 86 80M54 96Q70 104 86 96" stroke="#1f2937" stroke-width="3" fill="none"/>'}
};
function fig(k, w, a) { // a full fighter: body + optional weapon + optional armour
  const d = D[k];
  return `<svg class="fig" viewBox="-8 -40 160 250">
  <ellipse cx="70" cy="203" rx="46" ry="6" fill="#0006"/>
  <g transform="translate(70 200) scale(${d.sc}) translate(-70 -200)">
    <rect x="46" y="128" width="20" height="62" rx="7" fill="${d.lg}"/><rect x="74" y="128" width="20" height="62" rx="7" fill="${d.lg}"/>
    <rect x="43" y="184" width="25" height="15" rx="6" fill="${d.bt}"/><rect x="72" y="184" width="25" height="15" rx="6" fill="${d.bt}"/>
    <rect x="24" y="64" width="17" height="58" rx="8" fill="${d.sk}"/>
    <path d="M42 62Q70 52 98 62L92 135H48Z" fill="${d.su}"/>${d.ch}${a ? ASVG[a] : ''}
    <rect x="99" y="64" width="17" height="52" rx="8" fill="${d.sk}" transform="rotate(-12 106 66)"/>
    ${w ? `<g transform="translate(122 108)">${WSVG[w]}</g>` : ''}
    <rect x="62" y="52" width="16" height="10" fill="${d.sk}"/><circle cx="70" cy="38" r="20" fill="${d.sk}"/>${d.hd}
  </g></svg>`;
}
const wIcon = k => `<svg viewBox="-40 -40 80 90"><g>${WSVG[k]}</g></svg>`;
const aIcon = k => `<svg viewBox="30 40 80 110"><path d="M42 62Q70 52 98 62L92 135H48Z" fill="#475569"/>${ASVG[k]}</svg>`;

