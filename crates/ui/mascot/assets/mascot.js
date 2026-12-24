/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.690216
+ Revised: 	2026/12/24 12:39:29.379875
*/


{
const BASE_RED = '#e0443c', BONE = '#ece7dc', INK = '#17181c', DIM = '#2a2b30';
const ACCENTS = [['Blood','#e0443c'],['Ember','#ff7a1a'],['Gold','#e0b12e'],['Jade','#2fbf8a'],['Ice','#4fb6e0'],['Violet','#9b6cff'],['Rose','#ff4f9a']];
const CFG = window.KARTRES;
let RED = CFG.accent;
document.documentElement.style.setProperty('--red', RED);
// the same colour as numbers, for the see-through glows: Chrome 113 (Android 14's web view) paints color-mix inside
// drop-shadow in the text's colour
document.documentElement.style.setProperty('--red-rgb', [1, 3, 5].map(i => parseInt(RED.slice(i, i + 2), 16)).join(' '));
const ROMAN = n => [['X',10],['IX',9],['V',5],['IV',4],['I',1]].reduce((s,[r,v])=>{ while(n>=v){ s+=r; n-=v; } return s; },'');
const roman = CFG.roman;
const LVMODE = CFG.levelMode;
const NUM = n => roman ? ROMAN(n) : String(n);
const okCycle = v => Number.isSafeInteger(v) && v >= 1;
let N = CFG.length;
const clamp01 = v => Math.min(1, Math.max(0, v));
const $ = (r, k) => r.querySelector(`[data-k="${k}"]`);
const set = (r, k, a, v) => $(r,k).setAttribute(a, v);
const tf = (r, k, v) => { $(r,k).style.transform = v; };
const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
let MODE = 'set';
const TURN = 1700, SLIP = 2100, HIT = Math.round(TURN*.62), DRAIN = 1900;
/* a slip runs the turn's keyframes backwards over SLIP, so it slams home at the same 62%: the pain lands there, on the impact */
const SLIP_HIT = Math.round(SLIP*.62), STRAIN_AT = Math.round(SLIP*.34);
/* a held session: the figure strains up twice and is checked at 24% (HELD_C1) and 58% (HELD_AT), where the sounds land */
const HELD = 1300, HELD_C1 = Math.round(HELD*.24), HELD_AT = Math.round(HELD*.58);
const ADAPT_MS = 3300, DRAIN_MS = 2050, REVEAL_MS = 2300;
/* the spin is the adaptation taking form, so it comes first (over 58% of the moment) and "Adapted" lands when it is done; after it the figure barely moves */
const SPUN = .58, STAMP_AT = Math.round(ADAPT_MS*SPUN) + 60;
/* the turn: wind back, hold, slam forward past the mark, settle. Slips grind the other way, slower. */
const DRAWN = .34, WIND = .54, KO = [0,DRAWN,WIND,WIND+.02,.64,.8,1], KE = ['linear','cubic-bezier(.4,0,.6,1)','linear','cubic-bezier(.7,0,1,.6)','cubic-bezier(.2,.6,.4,1)','ease-in-out'];
const kfv = (from, to) => { const d = to - from, sg = Math.sign(d), m = Math.abs(d), back = from - sg*Math.max(m*.2, 5); return [from, from, back, back, to + sg*Math.max(m*.06, 2), to - sg*Math.max(m*.02, .8), to]; };
function slam(el, prop, to, fmt, delay = 0){
  const from = el._v; el._v = to;
  el.getAnimations().forEach(a=>a.cancel());
  el.style[prop] = fmt(to);
  if (RM || MODE === 'set' || from === undefined || from === to) return;
  if (MODE === 'reset'){ el.animate([{ [prop]: fmt(from) }, { [prop]: fmt(to) }], { duration: DRAIN, delay, fill: 'backwards', easing: 'cubic-bezier(.4,0,.2,1)' }); return; }
  el.animate(kfv(from, to).map((v,i)=>Object.assign({ [prop]: fmt(v), offset: KO[i] }, i < 6 ? { easing: KE[i] } : {})), { duration: MODE === 'slip' ? SLIP : TURN, delay, fill: 'backwards' });
}
const rot = (r, k, deg, delay) => slam($(r,k), 'transform', deg, v => `rotate(${v}deg)`, delay);
/* drawing the new progress: on a turn or a slip it is drawn smoothly during the wind-up and done before the slam lands; otherwise like slam */
const DRAW = Math.round(TURN*DRAWN);
function grow(el, prop, to, fmt){
  if (MODE !== 'turn' && MODE !== 'slip') return slam(el, prop, to, fmt);
  const from = el._v; el._v = to;
  el.getAnimations().forEach(a=>a.cancel());
  el.style[prop] = fmt(to);
  if (RM || from === undefined || from === to) return;
  el.animate([{ [prop]: fmt(from) }, { [prop]: fmt(to) }], { duration: DRAW, easing: 'cubic-bezier(.3,.1,.3,1)', fill: 'backwards' });
}
const pt = (r, deg) => { const a = deg*Math.PI/180; return [(r*Math.sin(a)).toFixed(2), (-r*Math.cos(a)).toFixed(2)]; };

/* eight-spoke wheel */
const SPOKE = i => `<g transform="rotate(${i*45})"><line class="fade" data-k="s${i}" x1="0" y1="-36" x2="0" y2="-150" stroke="${BONE}" stroke-width="7" stroke-linecap="round"/><line data-k="so${i}" x1="0" y1="-36" x2="0" y2="-150" stroke="${BASE_RED}" stroke-width="7" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/><circle class="fade" data-k="bd${i}" cy="-74" r="6.5"/><path class="fade" data-k="h${i}" d="M0 -125 C-8 -131 -8 -142 0 -147 C8 -142 8 -131 0 -125 Z"/><circle class="fade" data-k="k${i}" cy="-160" r="10"/></g>`;
/* completed levels in tiers: [small (0-4), big (0-4), great]; every mark is a piece of its own figure */
const TIERS = lv => { const m = Math.max(0, lv - 1); return [m % 5, Math.floor(m/5) % 5, Math.floor(m/25)]; };
/* the small mark that has just been added at this level (to pop it), or none when the level merged them into a big one */
const tierSmall = (r, k, lv) => { const n = TIERS(lv)[0]; return n ? $(r, k + (n - 1)) : null; };
/* big and great marks are pieces of each figure, not a row of emblems (asked for: "the counters are very unoriginal, just the symbol
   repeated"; chosen: "built into each figure"). TB lays out four slots of each: tb (big), tg (great) and, for a figure without small
   marks of its own, ts (small). tierMarks shows them from TIERS; tierPop pops the newest at the rebirth */
const TB = (big, great, small) => [0, 1, 2, 3].map(i => (small ? `<g class="fade" data-k="ts${i}" opacity="0">${small(i)}</g>` : '')
  + (big ? `<g class="fade" data-k="tb${i}" opacity="0">${big(i)}</g>` : '') + `<g class="fade" data-k="tg${i}" opacity="0">${great(i)}</g>`).join('');
const tierMarks = (r, lv) => { const n = TIERS(lv), on = [n[0], n[1], Math.min(n[2], 4)];
  ['ts', 'tb', 'tg'].forEach((k, t) => { for (let i = 0; i < 4; i++){ const e = $(r, k + i); if (e) e.setAttribute('opacity', i < on[t] ? 1 : 0); } }); };
const tierPop = (r, lv) => { const [sm, bg, gr] = TIERS(lv); ringPop(sm ? $(r, 'ts' + (sm - 1)) : bg ? $(r, 'tb' + (bg - 1)) : gr ? $(r, 'tg' + (Math.min(gr, 4) - 1)) : null); };
const GILT = '#d6bf7e', GILT_D = '#5a4a24';
const GLOW = 'style="filter:drop-shadow(0 0 4px rgb(var(--red-rgb) / 85%))"';
const arcD = (rad, a0, a1) => `M${pt(rad, a0).join(' ')} A${rad} ${rad} 0 0 1 ${pt(rad, a1).join(' ')}`;
const atP = (rad, a, body, turn = true) => { const [x, y] = pt(rad, a); return `<g transform="translate(${x} ${y})${turn ? ` rotate(${a})` : ''}">${body}</g>`; };
const star4 = (o, w = .28) => `M0 ${-o} L${o*w} ${-o*w} L${o} 0 L${o*w} ${o*w} L0 ${o} L${-o*w} ${o*w} L${-o} 0 L${-o*w} ${-o*w} Z`;
/* wheel: each big mark forges a quarter of a gilded iron tyre round its rim, with its rivets; each great one a glowing boss where a spoke meets the tyre's gap. They turn with the wheel */
const WH_TIERS = () => TB(i => `<path d="${arcD(129, 45 + 90*i - 34, 45 + 90*i + 34)}" fill="none" stroke="#0c0c0e" stroke-width="10"/><path d="${arcD(129, 45 + 90*i - 34, 45 + 90*i + 34)}" fill="none" stroke="${GILT}" stroke-width="7"/>${[-24, 0, 24].map(d => atP(129, 45 + 90*i + d, `<circle r="1.6" fill="${GILT_D}"/>`, false)).join('')}`,
  i => atP(129, 90*i, `<circle r="7.5" fill="#0c0c0e"/><circle r="6" fill="${BASE_RED}" ${GLOW}/><circle r="2.2" fill="#0c0c0e" opacity=".35"/>`, false));
/* triskele: a big gilded star among its rings of stars; a great one a glowing eight-pointed star */
const TRI_TIERS = () => TB(i => atP(134, 45 + 90*i, `<path d="${star4(12)}" fill="${GILT}" stroke="#0c0c0e" stroke-width="1.4"/><circle r="1.8" fill="${GILT_D}"/>`),
  i => atP(134, 90*i, `<path d="${star4(13)}" fill="${BASE_RED}" ${GLOW}/><path d="${star4(8)}" transform="rotate(45)" fill="${BASE_RED}"/><circle r="2" fill="#0c0c0e" opacity=".35"/>`));
/* spiral: a gilded cup carved among its rings (a cupule, as beside Galician rock-art spirals); a great one glows red */
const SP_TIERS = () => TB(i => atP(137, 45 + 90*i, `<circle r="11" fill="#0c0c0e"/><circle r="7.2" fill="none" stroke="${GILT}" stroke-width="3.4"/><circle r="2.6" fill="${GILT}"/>`, false),
  i => atP(137, 90*i, `<circle r="11" fill="#0c0c0e"/><circle r="8.6" fill="none" stroke="${GILT}" stroke-width="1.3"/><circle r="6" fill="${BASE_RED}" ${GLOW}/>`, false));
/* rosette: a gilded petal of its own flower set into the rings of dots; a great one a glowing red petal */
const RO_PETAL = 'M0 -14 Q7.5 0 0 14 Q-7.5 0 0 -14 Z';
const RO_TIERS = () => TB(i => atP(139, 45 + 90*i, `<path d="${RO_PETAL}" transform="scale(1.35)" fill="#0c0c0e"/><path d="${RO_PETAL}" fill="${GILT}" stroke="${GILT_D}" stroke-width="1"/><path d="M0 -9 L0 9" stroke="${GILT_D}" stroke-width="1" opacity=".7"/>`),
  i => atP(139, 90*i, `<path d="${RO_PETAL}" transform="scale(1.35)" fill="#0c0c0e"/><path d="${RO_PETAL}" fill="${BASE_RED}" ${GLOW}/>`));
/* labyrinth: a big carved stone beside it, gilded cup-and-ring in its face; a great one a glowing cup carved on the rim */
const MZ_STONE = 'M-15 -3 C-16 -11 -8 -16 0 -15 C9 -15 16 -10 15 -1 C15 8 9 14 0 14 C-9 14 -15 7 -15 -3 Z';
const MZ_TIERS = () => TB(i => { const [x, y] = [[-121, -114], [121, -114], [-134, -60], [134, -60]][i]; return `<g transform="translate(${x} ${y}) scale(${i > 1 ? .85 : 1})"><path d="${MZ_STONE}" fill="#8f897c" stroke="#0c0c0e" stroke-width="1.6"/><path d="${MZ_STONE}" transform="translate(2 2) scale(.8)" fill="#0c0c0e" opacity=".18"/><circle r="8.5" fill="none" stroke="#3a3731" stroke-width="1.6"/><circle r="5" fill="none" stroke="${GILT}" stroke-width="1.8"/><circle r="2.2" fill="${GILT}"/></g>`; },
  i => atP(142, [-12, 12, -32, 32][i], `<circle r="7.5" fill="#0c0c0e"/><circle r="6.5" fill="none" stroke="${BONE}" stroke-width="1.3" opacity=".8"/><circle r="3.8" fill="${BASE_RED}" ${GLOW}/>`, false));
const RINGS = [178,186,194,202].map((r,i)=>`<circle class="fade" data-k="r${i}" r="${r}" fill="none" stroke="${BONE}" stroke-width="2" stroke-dasharray="${i%2?'2 6':'14 6'}" opacity="0"/>`).join('');
/* triskele */
/* one triskele arm: a true, evenly wound spiral (Archimedean), leaving the centre and curling clockwise round its own eye at (46, 0).
   The old arm was four stitched half-circles, which made lumpy, uneven curls. off > 0 gives the parallel line that far in towards the eye. */
const ARM_C = 46, ARM_TURNS = 1.55, ARM_END = 5;
const armPts = (off = 0, from = 0) => { const pts = [], n = 180, T = ARM_TURNS*2*Math.PI;
  for (let k = Math.round(from*n); k <= n; k++){ const s = k/n, th = Math.PI + s*T, r = ARM_C - (ARM_C - ARM_END)*s, o = Math.min(off, r*.55);
    pts.push([ARM_C + (r - o)*Math.cos(th), (r - o)*Math.sin(th)]); }
  return pts; };
const armD = (off, from) => 'M' + armPts(off, from).map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join('L');
const ARM = armD(0);
/* flat shading, as on the skull and the serpent: a warm, see-through shadow along one side of a form; it darkens bone and accent alike */
const SHADE = 'rgba(70,45,20,.17)';
const DOTS = [122,130,138,146].map((r,i)=>`<circle class="fade" data-k="d${i}" r="${r}" fill="none" stroke="${BONE}" stroke-width="3" stroke-linecap="round" stroke-dasharray="0 ${(i+2)*4}" opacity="0"/>`).join('');
/* antler */
const LB = 'M-16 8 C-26 -18 -40 -46 -62 -72 S-100 -118 -88 -146', RB = 'M16 8 C26 -18 40 -46 62 -72 S100 -118 88 -146', TF = [.42,.66,.86], TL = [36,32,26];
/* ouroboros: drawn bent along the ring, seen from the side. s = distance along the ring (clockwise), d = offset outward (its back faces out) */
const R = 104, C = 2*Math.PI*R, TIP = 12, HS = 1.4, H0 = 52, SN = 70;
const DEG = s => s/R*180/Math.PI;
const P = (s, d) => { const a = s/R, r = R + d; return [+(r*Math.sin(a)).toFixed(2), +(-r*Math.cos(a)).toFixed(2)]; };
const smooth = (pts, closed = true) => { const n = pts.length, q = i => pts[(i+n)%n], f = p => p.join(' '); let d = 'M' + f(pts[0]); for (let i = 0; i < (closed ? n : n-1); i++){ const p0 = q(i-1), p1 = q(i), p2 = q(i+1), p3 = q(i+2); const c1 = [p1[0]+(p2[0]-p0[0])/6, p1[1]+(p2[1]-p0[1])/6].map(v=>v.toFixed(2)), c2 = [p2[0]-(p3[0]-p1[0])/6, p2[1]-(p3[1]-p1[1])/6].map(v=>v.toFixed(2)); d += `C${f(c1)} ${f(c2)} ${f(p2)}`; } return d + (closed ? 'Z' : ''); };
const PH = (s, d) => P(s*HS, d*HS), shapeH = sd => smooth(sd.map(([s,d]) => PH(s,d)));
const ss = (a, b, x) => { const t = Math.min(1, Math.max(0, (x-a)/(b-a))); return t*t*(3-2*t); };
/* the body: thin tail tip, thickest mid-body, a little narrower at the neck. th = head position in degrees */
/* A: how deep the body bends, in px; ph moves the bends along it.
   ride 0 (a session or a slip), seen side-on: one pure wave of a fixed 190 px wavelength runs along the body (head to tail on a session,
   tail to head on a slip); it reaches the neck, and the head rides it (see snakeTo). One-sided humps on the ring read as corners, and deeper,
   doubled waves fixed on the ground looked spiky and distorted.
   ride > 0 (kept for other calls): the bends ride forward at that fraction of the head's pace as humps rising from its back (its belly rests
   on the ring, its back faces out), the tail lifts and falls, and the bends fade before the neck. Only on the biting session does the tail calm. */
const SIDE_K = 2*Math.PI/190;
const hump = x => { const v = (1 - Math.cos(x))/2; return v*v; };
const WL = 84, bend = s => Math.sin(2*Math.PI*s/WL) + .18*Math.sin(2*Math.PI*s/(WL*.53) + 1.3);
function bodyD(th, A = 0, ph = 0, bite = false, ride = .6){ const sh = th/360*C, o = [], i = []; for (let k = 0; k <= SN; k++){ const u = k/SN, s = TIP + u*(sh-TIP), w = 2.4 + 19.6*ss(0,.5,u) - 2.4*ss(.86,1,u), y = A ? A*(1 - (ride ? ss(.66,.96,u) : 0))*((.55 + .45*Math.sqrt(w/22))*ss(0,.04,u)*(bite ? ss(0,.25,u) : 1)*(ride ? ((1 + bend(s - ride*sh)/1.18)/2)**2 + (bite ? 0 : .9*(1 - ss(.08,.4,u))*hump(ph - u*9)) : Math.sin(SIDE_K*(s - TIP) + ph))) : 0; o.push(P(s, y + w/2)); i.unshift(P(s, y - w/2)); } return smooth(o.concat(i)); }
const UPPER = shapeH([[-6,7.8],[4,9.6],[14,11],[24,10],[32,7.6],[37,4.4],[39.5,1],[37.5,-1.6],[28,-2.3],[18,-2.6],[8,-2.4],[1,-1.8],[-6,-3]]);
const JAW = shapeH([[0,-2.8],[10,-3.1],[20,-3.3],[30,-3],[35.5,-2.6],[34,-5.6],[26,-8.2],[14,-9.6],[4,-9.4],[0.5,-7.4],[-1,-4.8]]);
/* the throat stays put while the jaw swings on its hinge, so the joint never shows a gap */
const THROAT = shapeH([[-9,-2.6],[1,-2.7],[3.6,-4.8],[3.2,-8.4],[-1,-9.4],[-9,-7.4]]);
const poly = sd => 'M' + sd.map(([s,d]) => PH(s,d).join(' ')).join(' L') + 'Z';
/* the mouth shows only between the upper lip and the jaw: everything below the lip, clipped to everything above the (moving) jaw */
const MOUTH = poly([[1,-1.8],[8,-2.4],[18,-2.6],[28,-2.3],[37.5,-1.6],[40,-1],[40,-30],[-6,-30],[-6,-1.8]]);
/* its front edge runs from the jaw tip to where the upper lip tip sits when the jaw is fully open, so the open mouth is a clean wedge */
const rotAbout = (pt, c, deg) => { const a = deg*Math.PI/180, x = pt[0]-c[0], y = pt[1]-c[1]; return [+(c[0]+x*Math.cos(a)-y*Math.sin(a)).toFixed(2), +(c[1]+x*Math.sin(a)+y*Math.cos(a)).toFixed(2)]; };
const ABOVEJAW = (() => { const h = PH(0,-3), lipTip = rotAbout(PH(39,-1.4), h, -24); const pts = [[0,-2.8],[10,-3.1],[20,-3.3],[30,-3],[35.5,-2.6]].map(([a,b])=>PH(a,b)); const far = rotAbout(PH(39,24), h, -24); return 'M' + pts.concat([lipTip, far, PH(-8,24), PH(-8,-2.8)]).map(q=>q.join(' ')).join(' L') + 'Z'; })();
const tooth = (s, d0, d1, w) => { const a = PH(s-w, d0), b = PH(s+w, d0), c = PH(s, d1); return `M${a.join(' ')}L${b.join(' ')}L${c.join(' ')}Z`; };
const at = (s, d) => { const [x,y] = PH(s,d); return `translate(${x} ${y}) rotate(${DEG(s*HS).toFixed(2)}) scale(${HS})`; };
const TONGUE = smooth([PH(10,-2.1),PH(18,-2.2),PH(30,-1.9),PH(40,-1.4),PH(48,-1.2)], false) + ` M${PH(48,-1.2).join(' ')} L${PH(53,0.6).join(' ')} M${PH(48,-1.2).join(' ')} L${PH(53,-3).join(' ')}`;
const HINGE = PH(0,-3).join(' '), PITCH = 17;
const HEAD_A = `<g clip-path="url(#obmc)"><path d="${MOUTH}" fill="#3b2326"/>
<path d="${tooth(10,-2.4,-4.2,.8)} ${tooth(18,-2.6,-4.4,.8)} ${tooth(26,-2.4,-4.1,.7)}" fill="#efe7d6"/></g>
`;
const HEAD_B = `<g data-k="jawg"><g data-k="tg" class="fade" clip-path="url(#obtg)"><path d="${TONGUE}" fill="none" stroke="${BASE_RED}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><animateTransform class="smil" attributeName="transform" type="rotate" values="-11 0 0;-11 0 0;0 0 0;-1.5 0 0;0 0 0;-11 0 0" keyTimes="0;.6;.68;.76;.84;1" calcMode="spline" keySplines=".4 0 .2 1;.2 .8 .3 1;.4 0 .6 1;.4 0 .6 1;.6 0 .8 .4" dur="3.4s" repeatCount="indefinite"/></path></g><path d="${JAW}" fill="#e2d8c3"/>
<path d="${tooth(14,-3.2,-1.6,.7)} ${tooth(22,-3.3,-1.7,.7)} ${tooth(30,-3,-1.5,.6)}" fill="#efe7d6"/>
<path d="${smooth([PH(6,-6.5),PH(18,-7.2),PH(30,-5)], false)}" fill="none" stroke="#c9bea6" stroke-width="1"/>
<animateTransform data-k="jaw" attributeName="transform" type="rotate" additive="sum" values="0 ${HINGE};24 ${HINGE};24 ${HINGE};0 ${HINGE}" keyTimes="0;.32;.5;.6" dur="${TURN/1000}s" begin="indefinite" fill="remove"/></g>
<path d="${THROAT}" fill="#e2d8c3"/>
<path d="${UPPER}" fill="url(#obg)"/>
<path d="${smooth([PH(1,-2.2),PH(10,-2.75),PH(20,-2.95),PH(30,-2.65),PH(36.5,-1.9)], false)}" fill="none" stroke="#5a4f42" stroke-width="1.3" stroke-linecap="round"/>
<path d="${smooth([PH(3,-1.1),PH(14,-1.3),PH(26,-1.1),PH(35.5,-0.2)], false)}" fill="none" stroke="#e6dcc6" stroke-width="2.6" stroke-linecap="round"/>
<path d="${smooth([PH(-6,2.2),PH(6,3.2),PH(18,4.2)], false)}" fill="none" stroke="#4a4036" stroke-width="2.4" stroke-linecap="round"/>
<path d="${smooth([PH(8,8.6),PH(16,9.8),PH(26,8.6)], false)}" fill="none" stroke="#5a4f42" stroke-width="1.1" stroke-linecap="round" opacity=".7"/>
<g transform="${at(22,4.6)}"><circle r="3.3" fill="#2b2219" stroke="#e6dcc6" stroke-width=".6"/><ellipse rx=".8" ry="2.6" fill="#0d0b09"/><circle cx="1.2" cy="-1.3" r=".7" fill="#fff"/></g>
<circle transform="${at(36,3)}" r=".9" fill="#2b2219"/>`;
/* natural skin: pale belly, darker back, a fine scale texture and dark saddle blotches */
const RG = R + 16, gs = (r, c) => `<stop offset="${(r/RG).toFixed(3)}" stop-color="${c}"/>`;
const blotch = s => smooth([[s-3.8,3.4],[s-2,6],[s+2.4,6.2],[s+4,3.8],[s+2,0.8],[s-2.4,1]].map(([a,b])=>P(a,b)));
const SKIN_DEFS = `<radialGradient id="obg" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="${RG}">${gs(R-12,'#efe7d6')}${gs(R-5,'#ddd2bb')}${gs(R+2,'#bfb194')}${gs(R+9,'#8e8068')}${gs(RG,'#6b604f')}</radialGradient>
<pattern id="obs" width="5" height="4" patternUnits="userSpaceOnUse"><path d="M0 4 Q2.5 0 5 4" fill="none" stroke="#4a4036" stroke-width=".5" opacity=".35"/></pattern>
<g id="obd">${Array.from({length:45},(_,i)=>{ const s = i*8/180*Math.PI*R; return `<path d="${blotch(s)}" fill="#4f4438" opacity=".85"/><circle cx="${P(s+DEG(1)*0+7,-3.6)[0]}" cy="${P(s+7,-3.6)[1]}" r="1.4" fill="#7d725f" opacity=".7"/>`; }).join('')}</g>`;
/* serpent: its level marks are bands round its body just behind the head (it has no countable marks of its own): a dark band per small
   mark, a gilded band per big one, a glowing red band per great one, greatest nearest the head. They sit in the skin, so they ride and
   bend with it and the body clips them */
const SN_BAND = (fill, extra = '') => `<rect x="-2.6" y="${-R - 24}" width="5.2" height="48" rx="1.5" fill="${fill}" ${extra}/>`;
const SN_TIERS = () => TB(i => `<g data-k="snb${i}">${SN_BAND(GILT)}<rect x="-.7" y="${-R - 24}" width="1.4" height="48" fill="${GILT_D}" opacity=".5"/></g>`,
  i => `<g data-k="sng${i}">${SN_BAND(BASE_RED, GLOW)}</g>`, i => `<g data-k="sns${i}">${SN_BAND('#2e251c', 'opacity=".75"')}</g>`);
const snakeBands = (r, lv) => { const [sm, bg, gr] = TIERS(lv); let n = 0;
  const put = (k, c) => { for (let i = 0; i < c; i++) set(r, k + i, 'transform', `rotate(${-(19 + 6.5*n++)})`); };
  put('sng', Math.min(gr, 4)); put('snb', bg); put('sns', sm); };
/* cubic-bezier easing, computed frame by frame for the serpent's redrawn body */
const bez = (x1, y1, x2, y2) => x => { let t = x; for (let i = 0; i < 6; i++){ const cx = 3*x1*t*(1-t)**2 + 3*x2*t*t*(1-t) + t**3 - x, dx = 3*x1*(1-t)**2 + 6*(x2-x1)*t*(1-t) + 3*(1-x2)*t*t; if (Math.abs(dx) < 1e-6) break; t = Math.min(1, Math.max(0, t - cx/dx)); } return 3*y1*t*(1-t)**2 + 3*y2*t*t*(1-t) + t**3; };
const EASE = bez(.4,0,.2,1);
/* move the snake: the head and the body are redrawn together on every frame, so the head never parts from the neck */
function snakeTo(r, to){
  const hd = $(r,'hd'), ha = $(r,'hdA'), bd = $(r,'bd'), bc = $(r,'bc'), from = hd._v; hd._v = to;
  const L = Math.floor((to-1e-6)/360), lvOf = v => Math.floor((v-1e-6)/360), bth = (v, l = L) => Math.min(360, Math.max(20, v - 360*l));
  /* the body is always drawn in the same level as the head it is given (l), so the head never parts from the neck */
  const sk = $(r,'skin'), bite = bth(to) >= 359.9, put = (v, A = 0, ph = 0, l = L, ride = .6) => { sk.style.transform = `rotate(${v.toFixed(2)}deg)`;
    /* side-on (ride 0) the head leads: it rides the wave right at the neck, rising, dipping and tilting with it, and the wave runs back from it */
    let ht = `rotate(${v.toFixed(2)}deg)`; if (A && !ride){ const x = SIDE_K*(bth(v, l)/360*C - TIP) + ph, y1 = .97*A*Math.sin(x), tilt = -Math.atan(.97*A*SIDE_K*Math.cos(x))*180/Math.PI;
      ht += ` translate(0px, ${(-(R + y1)).toFixed(2)}px) rotate(${tilt.toFixed(2)}deg) translate(0px, ${R}px)`; }
    hd.style.transform = ha.style.transform = ht; const d = bodyD(bth(v, l), A, ph, l === L ? bite : bth(v, l) >= 359.9, ride); bd.setAttribute('d', d); bc.setAttribute('d', d); };
  cancelAnimationFrame(hd._raf);
  if (RM || MODE === 'set' || from === undefined || from === to){ put(to); return; }
  const crossing = Math.floor((from-1e-6)/360) !== L;
  if (crossing && MODE !== 'reset' && MODE !== 'slip'){ put(to); return; }
  /* a session slithers like a real snake: the S-curves stay put on the ground and the body flows on through them, the head steering along the ring
     and the tail swaying; one smooth, even glide (no lunge, no bounce) that arrives on its mark on the impact (62%, HIT) with the sound, then the
     curves relax back into the ring */
  const dur = MODE === 'slip' ? SLIP : crossing ? DRAIN : TURN, t0 = performance.now(), d0 = to - from, glide = bez(.42,0,.58,1), g1 = bez(.4,0,.6,1), hu = HIT / TURN;
  /* on the biting session the wave calms before the bite, so the head closes on the still tail tip */
  const slither = u => [from + d0*glide(clamp01((u - .04) / (hu - .04))), 7*g1(clamp01(u / .15))*(1 - g1(clamp01((u - hu) / (.95 - hu))))*(bite ? 1 - g1(clamp01((u - DRAWN) / (hu - .04 - DRAWN))) : 1), 2*Math.PI*3*clamp01(u / (hu + .15)), L, 0];
  /* a slip is dragged back faster and faster and stops dead on the impact (SLIP_HIT), the bends jolting wide, then it recoils and shudders still */
  const hitU = SLIP_HIT / SLIP, drag = bez(.55,0,.9,.55), jolt = u => { const k = (u - hitU) / (1 - hitU); return Math.exp(-k*5) * Math.sin(k*Math.PI*6); };
  /* across a level (a level lost) the serpent can't be dragged back through the bite: it strains where it is and is thrown back onto its old,
     longer body on the impact, each drawn in its own level */
  const lf = lvOf(from), back = crossing ? .02 : .05;
  /* seen side-on like a session, but driven backwards: the same smooth wave runs the other way, tail to head, quickening as it is dragged back;
     on the impact it is thrown into one deep, fast shudder that dies away */
  const wv = u => -2*Math.PI*(3.2*u*dur/1000 + 2.5*clamp01((u - hitU) / (1 - hitU)));
  const slipped = u => u < hitU ? (crossing ? [from, 2 + 4*clamp01(u / hitU), wv(u), lf, 0] : [from + (to-from)*drag(clamp01((u - .06) / (hitU - .06))), 2 + 4*clamp01(u / hitU), wv(u), L, 0])
    : [Math.min(to - (to-from)*back*jolt(u), 360*(L+1) - .5), 10*Math.exp(-(u - hitU)/(1 - hitU)*4), wv(u), L, 0];
  if (MODE === 'slip') { const f = now => { const u = Math.min(1, (now - t0) / dur); put(...(u < 1 ? slipped(u) : [to])); if (u < 1) hd._raf = requestAnimationFrame(f); }; hd._raf = requestAnimationFrame(f); return; }
  const frame = now => { const u = Math.min(1, (now - t0) / dur); if (crossing) put(from + (to-from)*EASE(u)); else put(...(u < 1 ? slither(u) : [to])); if (u < 1) hd._raf = requestAnimationFrame(frame); };
  hd._raf = requestAnimationFrame(frame);
}
/* rebirth: the newborn serpent grows smoothly from a short body to where the plan puts it */
function snakeEase(r, from, to, dur, wait = 0){
  const hd = $(r,'hd'), ha = $(r,'hdA'), bd = $(r,'bd'), bc = $(r,'bc'); hd._v = to;
  const sk = $(r,'skin'), L = Math.floor((to-1e-6)/360), put = v => { hd.style.transform = ha.style.transform = sk.style.transform = `rotate(${v.toFixed(2)}deg)`; const d = bodyD(Math.min(360, Math.max(20, v - 360*L))); bd.setAttribute('d', d); bc.setAttribute('d', d); };
  cancelAnimationFrame(hd._raf); put(from);
  const t0 = performance.now() + wait, frame = now => { const u = Math.min(1, Math.max(0, (now - t0) / dur)); put(from + (to-from)*bez(.2,.7,.3,1)(u)); if (u < 1) hd._raf = requestAnimationFrame(frame); };
  hd._raf = requestAnimationFrame(frame);
}

/* stag skull, front view */
/* stag: its level marks are carved and set into the skull (it has no countable marks of its own): a carved dot in a row between the eyes per small
   mark, a gilded stud beside the nose per big one, a glowing red stone below the nose per great one */
const SK_TIERS = () => TB(i => { const [x, y] = [[-16, 84], [16, 84], [-15, 104], [15, 104]][i]; return `<circle cx="${x}" cy="${y}" r="4.6" fill="${GILT}" stroke="#6d675c" stroke-width="1.3"/><circle cx="${x}" cy="${y}" r="2" fill="none" stroke="${GILT_D}" stroke-width="1"/>`; },
  i => { const [x, y] = [[0, 128], [-7, 137], [7, 137], [0, 146]][i]; return `<circle cx="${x}" cy="${y}" r="3.1" fill="${BASE_RED}" stroke="#6d675c" stroke-width="1" ${GLOW}/>`; },
  i => `<circle cx="${-15 + 10*i}" cy="64" r="3" fill="#6d675c"/><circle cx="${-15 + 10*i}" cy="64" r="3" fill="none" stroke="#f1ebdd" stroke-width=".8" transform="translate(.6 .6)" opacity=".6"/>`);
const SK_R = [[0,-6],[14,-5],[24,0],[31,10],[38,22],[42,32],[38,42],[30,50],[27,66],[25,92],[21,118],[16,140],[9,155]];
const SKULL_D = smooth(SK_R.concat([[0,160]], SK_R.slice(1).reverse().map(([x,y])=>[-x,y])));
const ORBIT_R = smooth([[12,22],[30,20],[40,31],[32,44],[16,40]]), ORBIT_L = smooth([[-12,22],[-30,20],[-40,31],[-32,44],[-16,40]]);
const NASAL = smooth([[0,74],[6,86],[6.5,102],[3.5,114],[0,118],[-3.5,114],[-6.5,102],[-6,86]]);

const OPTIONS = [
{ reset: (r, st) => { const el = tierSmall(r, 'r', st.lv); if (el){ el.style.transformBox = 'fill-box'; el.style.transformOrigin = '50% 50%'; el.animate([{opacity:0,transform:'scale(1.25)'},{opacity:1,transform:'scale(.97)',offset:.6},{opacity:.75,transform:'scale(1)'}],{duration:900,delay:250,fill:'backwards',easing:'cubic-bezier(.2,.8,.3,1)'}); } }, adapt: r => $(r,'spin').animate([{transform:'rotate(0deg)',easing:'cubic-bezier(.4,0,.6,1)'},{transform:'rotate(-26deg)',offset:.1},{transform:'rotate(-26deg)',offset:.14,easing:'cubic-bezier(.2,.7,.4,1)'},{transform:'rotate(1094deg)',offset:SPUN,easing:'ease-in-out'},{transform:'rotate(1080deg)',offset:SPUN + .08},{transform:'rotate(1080deg)'}],{duration:ADAPT_MS}), seed:`<circle r="40" fill="${BASE_RED}" opacity=".5" stroke="none"/><circle r="25" fill="${BASE_RED}" stroke="none"/><circle r="11" fill="#fff" opacity=".85" stroke="none"/>${[0,1,2,3,4,5,6,7].map(i=>`<line transform="rotate(${i*45})" y1="-31" y2="-41" stroke-width="4"/>`).join('')}`, sw:'17%', lvInHeart:true, kick:'From the Dharma wheel', name:'Eight-spoke wheel', verb:'turned',
  desc:'A helm-style Dharma wheel. Every session that beats your recent results charges it: the wheel turns a heavy notch and red creeps further round the rim and spokes. When the rim closes you have adapted, and it forges another outer ring.',
  svg:`<svg viewBox="-212 -212 424 424" aria-hidden="true"><g class="breathe piv"><circle r="212" fill="none"/>${RINGS}<g class="piv creak" data-k="spin"><circle r="180" fill="none"/><g class="piv" data-k="w"><circle r="172" fill="none"/><circle class="fade" data-k="in" r="101" fill="none" stroke-width="3.5"/>${[0,1,2,3,4,5,6,7].map(SPOKE).join('')}<circle r="118" fill="none" stroke="${BONE}" stroke-width="13"/><circle data-k="rp" r="118" fill="none" stroke="${BASE_RED}" stroke-width="13" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100" transform="rotate(-90)"/><circle r="114.1" fill="none" stroke="${SHADE}" stroke-width="5.5"/>${WH_TIERS()}<g class="piv" data-k="spk"><circle r="172" fill="none"/><circle data-k="spkc" cy="-118" r="6.5" fill="#fff" opacity="0" style="filter:drop-shadow(0 0 7px var(--red))"/></g><circle class="fade" data-k="hub" r="34" fill="${INK}" stroke-width="8"/><circle r="31.4" fill="none" stroke="${SHADE}" stroke-width="3.2"/><circle r="22" fill="none" stroke="#3a3b42" stroke-width="2"/></g></g></g><text data-k="lv" y="11" text-anchor="middle" font-family="Grenze,serif" font-size="30" font-weight="700" fill="${BASE_RED}">I</text></svg>`,
  draw(r, st){ const { t, p, lv } = st, k = Math.floor(p*8 + 1e-9), full = p >= 1, mv = (MODE === 'turn' || MODE === 'slip') && !RM;
    rot(r,'w',t*360/N); grow($(r,'rp'),'strokeDashoffset',100*(1-p),v=>`${v.toFixed(2)}px`); grow($(r,'spk'),'transform',p*360,v=>`rotate(${v}deg)`);
    if (mv) $(r,'spkc').animate([{opacity:0},{opacity:1,offset:.04},{opacity:1,offset:DRAWN},{opacity:0,offset:DRAWN+.08},{opacity:0}],{duration:TURN});
    const nch = [0,1,2,3,4,5,6,7].filter(i => $(r,'so'+i)._on !== undefined && $(r,'so'+i)._on !== (i < k)).length, gap = Math.min(150, Math.round((DRAW - 520) / Math.max(nch - 1, 1)));
    let j = 0; const order = MODE === 'slip' ? [7,6,5,4,3,2,1,0] : [0,1,2,3,4,5,6,7];
    for (const i of order){ const on = i < k, so = $(r,'so'+i), ch = so._on !== undefined && so._on !== on; so._on = on;
      /* hub-out on a charge, rim-in on a slip, all at once otherwise */
      let dl = [0,0,0,0], d = 0;
      if (MODE === 'reset'){ const b = (7-i)*90; dl = [b,b,b,b]; d = 600; }
      else if (mv && ch){ d = 340; d = 260; if (MODE === 'turn'){ const b = 40 + j*gap; dl = [b, b+120, b+190, b+250]; } else { const b = 40 + j*gap; dl = [b+250, b+170, b+90, b]; } j++; }
      so.style.transition = d ? `stroke-dashoffset ${d}ms cubic-bezier(.3,.7,.3,1) ${dl[0]}ms` : 'none';
      so.style.strokeDashoffset = on ? '0px' : '100px';
      ['bd','h','k'].forEach((q,n)=>{ $(r,q+i).style.transitionDelay = `${dl[n+1]}ms`; $(r,q+i).style.transitionDuration = mv && ch ? '260ms' : ''; set(r,q+i,'fill',on?RED:BONE); });
      set(r,'s'+i,'stroke',BONE); }
    for (const q of ['in','hub']){ $(r,q).style.transitionDelay = mv && full ? `${Math.round(DRAW*.6)}ms` : '0ms'; set(r,q,'stroke',full?RED:BONE); }
    for (let i=0;i<4;i++) set(r,'r'+i,'opacity',i<TIERS(lv)[0]?.75:0); $(r,'lv').textContent = NUM(lv); } },
{ devour: r => {
    /* the three become one: still joined at the centre, the three spirals wind in on each other like a vortex, faster as they tighten, and close into the core */
    const f = (th, s, offset, easing, o = 1) => Object.assign({ transform: `rotate(${th}deg) scale(${s})`, opacity: o, offset }, easing ? { easing } : {});
    [0,1,2].forEach(i => $(r,'arm'+i).animate(holdFor([f(0,1,0,'linear'), f(0,.88,.22,'linear'), f(0,.64,.45,'linear'), f(0,.37,.66,'linear'), f(0,.14,.84,'linear'), f(0,.04,.96,'linear'), f(0,.02,1,undefined,0)]),{duration:DRAIN_MS+REVEAL_MS+400}));
  },
  reset: (r, st) => {
    /* reborn: the arms shoot back out of the core and lock into place */
    if (!RM) [0,1,2].forEach(i => { const e = $(r,'arm'+i); e.getAnimations().forEach(a=>a.cancel());
      e.animate([{transform:'rotate(-240deg) scale(.08)',opacity:0},{transform:'rotate(14deg) scale(1.12)',opacity:1,offset:.5},{transform:'rotate(-4deg) scale(.97)',offset:.75},{transform:'none',opacity:1}],{duration:1150,delay:i*70,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); });
    const el = tierSmall(r, 'd', st.lv); if (el){ el.style.transformBox = 'fill-box'; el.style.transformOrigin = '50% 50%'; el.animate([{opacity:0,transform:'scale(1.25)'},{opacity:1,transform:'scale(.97)',offset:.6},{opacity:.8,transform:'scale(1)'}],{duration:900,delay:250,fill:'backwards',easing:'cubic-bezier(.2,.8,.3,1)'}); } }, adapt: r => { /* one rotation from the adaptation through the devour, so it never stops: it winds back, spins (the adaptation taking
    form), drifts slowly under "Adapted", then speeds up again through the vortex (the devour only shrinks the arms) */
    const T = ADAPT_MS + DRAIN_MS, at = ms => ms / T, dv = (f, deg) => ({ transform:`rotate(${deg}deg)`, offset: at(ADAPT_MS + f*DRAIN_MS), easing:'linear' });
    $(r,'spin').animate([{transform:'rotate(0deg)',easing:'cubic-bezier(.4,0,.6,1)'},{transform:'rotate(-26deg)',offset:at(.1*ADAPT_MS)},{transform:'rotate(-26deg)',offset:at(.14*ADAPT_MS),easing:'cubic-bezier(.45,0,.3,1)'},{transform:'rotate(1080deg)',offset:at(SPUN*ADAPT_MS),easing:'linear'},dv(0,1120),dv(.22,1147),dv(.45,1232),dv(.66,1412),dv(.84,1707),dv(.96,2002),{transform:'rotate(2112deg)'}],{duration:T}); /* the glow goes on the whole drawing, outside the carved-relief lighting, so it stays a glow */ r.querySelector('.stage > svg:not(.rune)').animate([{filter:'none'},{filter:'drop-shadow(0 0 14px rgb(var(--red-rgb) / 100%))',offset:.3},{filter:'drop-shadow(0 0 14px rgb(var(--red-rgb) / 100%))',offset:.75},{filter:'none'}],{duration:1900}); }, seed:'', sw:'20%', bright:true, longSpin:true, lvInHeart:true, kick:'Celtic triple spiral', name:'Triskele', verb:'turned',
  desc:'Three arms: load, recover, grow. Every stronger session coils the spiral tight and whips it round in a blur as fire runs further out along the arms. When all three burn you have adapted; each level thickens the arms and adds a ring of stars.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="twinkle piv"><circle r="150" fill="none"/>${DOTS}</g>${TRI_TIERS()}<g class="breathe piv"><g class="piv" data-k="spin"><circle r="150" fill="none"/><g class="piv" data-k="coil"><circle r="150" fill="none"/>
${[1,2].map(n=>`<g data-k="ew${n}" opacity="0"><g class="piv" data-k="e${n}" fill="none" stroke="${BONE}" stroke-linecap="round" opacity="${n===1?.4:.2}"><circle r="116" stroke="none"/>${[0,120,240].map(a=>`<path transform="rotate(${a})" d="${ARM}"/>`).join('')}</g></g>`).join('')}
<g class="piv wind"><circle r="116" fill="none"/><g class="piv" data-k="w"><circle r="116" fill="none"/>${/* charged arms are drawn last, so the middle takes the colour of the fire */[0,120,240].map((a,i)=>`<g data-k="arm${i}"><path class="fade" data-k="a${i}" transform="rotate(${a})" d="${ARM}" fill="none" stroke-width="10" stroke-linecap="round"/><path class="flick" data-k="g${i}" transform="rotate(${a})" d="${ARM}" fill="none" stroke="${BASE_RED}" stroke-width="10" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/><path data-k="sh${i}" transform="rotate(${a})" fill="none" stroke="${SHADE}" stroke-linecap="round" stroke-linejoin="round"/><path data-k="fl${i}" transform="rotate(${a})" d="${ARM}" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" pathLength="100" stroke-dasharray="3 300" stroke-dashoffset="3" opacity="0" style="filter:drop-shadow(0 0 6px var(--red))"/></g>`).reverse().join('')}</g></g></g></g></g><circle class="tk-hub" r="15" fill="${INK}" stroke="${BONE}" stroke-width="3"/><text data-k="lv" y="5" text-anchor="middle" font-family="Grenze,serif" font-size="14" font-weight="700" fill="${BASE_RED}">I</text></svg>`,
  draw(r, st){
    const { t, p, lv } = st, w = 12.5 + .8*Math.min(lv-1,5), moving = (MODE === 'turn' || MODE === 'slip') && !RM;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    rot(r,'w',t*360/N); rot(r,'e1',t*360/N,70); rot(r,'e2',t*360/N,140);
    if ($(r,'sh0')._w !== w){ const bw = w*.42, d = armD(w/2 - bw/2 - .3, .05); for (let i=0;i<3;i++){ const e = $(r,'sh'+i); e._w = w; e.setAttribute('d', d); e.setAttribute('stroke-width', bw.toFixed(2)); } }
    for (let i=0;i<3;i++){ set(r,'a'+i,'stroke',BONE); set(r,'a'+i,'stroke-width',w); set(r,'g'+i,'stroke-width',w); const f = clamp01(p*3-i), fl = $(r,'fl'+i), was = fl._v, dl = MODE === 'reset' ? (2-i)*260 : 0; if (MODE === 'reset'){ slam($(r,'g'+i),'strokeDashoffset',100*(1-f),v=>`${v.toFixed(2)}px`, dl); slam(fl,'strokeDashoffset',3-100*f,v=>`${v.toFixed(2)}px`, dl); } else { grow($(r,'g'+i),'strokeDashoffset',100*(1-f),v=>`${v.toFixed(2)}px`); grow(fl,'strokeDashoffset',3-100*f,v=>`${v.toFixed(2)}px`); } fl.setAttribute('stroke-width', w*.5); if (moving && was !== undefined && was !== fl._v) fl.animate([{opacity:0},{opacity:1,offset:.04},{opacity:1,offset:DRAWN},{opacity:0,offset:DRAWN+.08},{opacity:0}],{duration:TURN}); }
    set(r,'e1','stroke-width',w); set(r,'e2','stroke-width',w);
    for (let i=0;i<4;i++) set(r,'d'+i,'opacity',i<TIERS(lv)[0]?.8:0);
    if (moving){
      const dur = MODE === 'slip' ? SLIP : TURN;
      for (const n of [1,2]) $(r,'ew'+n).animate([{opacity:0},{opacity:1,offset:.42},{opacity:1,offset:.6},{opacity:0}],{duration:dur});
      $(r,'coil').animate([{transform:'scale(1)'},{transform:'scale(1)',offset:DRAWN,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'scale(.86)',offset:WIND,easing:'linear'},{transform:'scale(.86)',offset:WIND+.02,easing:'cubic-bezier(.7,0,1,.6)'},{transform:'scale(1.12)',offset:.64,easing:'cubic-bezier(.2,.6,.4,1)'},{transform:'scale(.97)',offset:.78},{transform:'scale(1)'}],{duration:dur});
    }
    $(r,'lv').textContent = NUM(lv);
  } },
{ reset: (r, st) => { if (!RM){
    /* renewal: a glowing spirit of the next, larger antlers draws itself on the bare skull, then fades: what the coming sessions will grow */
    const sp = $(r,'spirit'), k = 1 + .04*Math.min(st.lv-1,4), bw = 7 + 1.5*Math.min(st.lv-1,5);
    sp.setAttribute('transform', `translate(0 6) scale(${k}) translate(0 -6)`);
    sp.querySelectorAll('path').forEach(e => { const tine = e.classList.contains('spt'); e.setAttribute('stroke-width', tine ? bw*.75 : bw);
      e.animate([{strokeDashoffset:'100px'},{strokeDashoffset:'0px'}],{duration:tine ? 380 : 620,delay:tine ? 520 : 180,easing:'cubic-bezier(.3,.1,.3,1)',fill:'both'}); });
    sp.animate([{opacity:0},{opacity:.95,offset:.1},{opacity:.95,offset:.55},{opacity:0}],{duration:2300,delay:120,fill:'backwards'}); }
    r.querySelector('.eyeglow').animate([{filter:'drop-shadow(0 0 2px rgb(var(--red-rgb) / 40%))'},{filter:'drop-shadow(0 0 22px rgb(236 143 138))',offset:.25},{filter:'drop-shadow(0 0 2px rgb(var(--red-rgb) / 40%))'}],{duration:1200}); }, adapt: r => {
    const hold = (a, b) => [{transform:'none'},{transform:a,offset:.2,easing:'ease-out'},{transform:b,offset:.8},{transform:'none'}];
    $(r,'fig').animate(hold('translateY(-22px) scale(1.12)','translateY(-18px) scale(1.1)'),{duration:3300});
    $(r,'mand').animate(hold('translateY(26px)','translateY(24px)'),{duration:3300});
    $(r,'maw').animate([{opacity:0},{opacity:1,offset:.15},{opacity:1,offset:.85},{opacity:0}],{duration:3300});
    $(r,'ant').animate([{stroke:BONE,filter:'none'},{stroke:RED,filter:'drop-shadow(0 0 12px rgb(var(--red-rgb) / 100%))',offset:.2},{stroke:RED,filter:'drop-shadow(0 0 12px rgb(var(--red-rgb) / 100%))',offset:.8},{stroke:BONE,filter:'none'}],{duration:3300});
  }, seed:`<g transform="rotate(-90) scale(.42)" stroke-width="13">${[0,120,240].map(a=>`<path transform="rotate(${a})" d="${ARM}"/>`).join('')}</g>`, oy:'2.45%', sw:'13%', kick:'Cernunnos, the antlered god', name:'Antlered skull', verb:'grown', shedOnReset:true,
  desc:'The stag skull of the horned god. Every stronger session grows its antlers further. When they are complete you have adapted: they shed and the next set grows back bigger. The level burns in one eye.',
  svg:`<svg viewBox="-160 -178 320 368" aria-hidden="true"><defs><clipPath id="skc"><path d="${SKULL_D}"/></clipPath></defs><g class="fig" data-k="fig">
<g class="old old-l" data-k="oL" opacity="0"></g><g data-k="spirit" opacity="0"></g><g class="old old-r" data-k="oR" opacity="0"></g>
<g data-k="ant" fill="none" stroke="${BONE}" stroke-linecap="round" stroke-linejoin="round"><path class="grow" data-k="b0" d="${LB}" pathLength="100" stroke-dasharray="100 200"/><path class="grow" data-k="b1" d="${RB}" pathLength="100" stroke-dasharray="100 200"/><path data-k="n0" d="${LB}" stroke="${BASE_RED}" pathLength="100" stroke-dasharray="0 300" opacity="0" style="filter:drop-shadow(0 0 6px var(--red))"/><path data-k="n1" d="${RB}" stroke="${BASE_RED}" pathLength="100" stroke-dasharray="0 300" opacity="0" style="filter:drop-shadow(0 0 6px var(--red))"/>${[0,1,2,3,4,5].map(i=>`<path class="grow" data-k="t${i}" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`).join('')}</g>
<g>
<ellipse data-k="maw" cx="0" cy="166" rx="9" ry="11" fill="#2a1416" opacity="0"/><g class="clack"><g data-k="mand"><path d="M-15 112 C-17 136 -11 158 0 169 C11 158 17 136 15 112 L9 116 C10 138 6 151 0 155 C-6 151 -10 138 -9 116 Z" fill="#d6d0c3"/><path d="M-6.5 158 h3.4 v6 h-3.4 Z M-1.7 159 h3.4 v6 h-3.4 Z M3.1 158 h3.4 v6 h-3.4 Z" fill="${BONE}"/></g></g>
<ellipse cx="-18" cy="3" rx="9" ry="4.5" fill="#cfc8b9" stroke="#a7a196"/><ellipse cx="18" cy="3" rx="9" ry="4.5" fill="#cfc8b9" stroke="#a7a196"/>
<path d="${SKULL_D}" fill="${BONE}"/>
<rect x="0" y="-10" width="60" height="180" fill="#d3ccbd" clip-path="url(#skc)"/>
<path d="M0 32 L0 58 M-38 18 C-30 13 -18 13 -11 17 M38 18 C30 13 18 13 11 17 M-30 52 C-26 70 -22 88 -19 104 M30 52 C26 70 22 88 19 104" fill="none" stroke="#a7a196" stroke-width="1.7" stroke-linecap="round"/>${SK_TIERS()}
<g class="glint" transform="translate(0 15) scale(.095) rotate(-90)" fill="none" stroke="#8d8a83" stroke-width="18" stroke-linecap="round">${[0,120,240].map(a=>`<path transform="rotate(${a})" d="${ARM}"/>`).join('')}</g>
<path d="${ORBIT_L} ${ORBIT_R}" fill="${INK}"/>
<path d="${NASAL}" fill="${INK}"/>
<g class="eyeglow"><circle cx="-26" cy="32" r="8" fill="${BASE_RED}"/><text data-k="lv" x="-26" y="36" text-anchor="middle" font-family="Grenze,serif" font-size="11" font-weight="700" fill="${INK}">I</text></g>
<circle class="ember-eye" cx="26" cy="32" r="2" fill="${BASE_RED}" opacity=".55"/><g class="crack" transform="translate(-16 6)"><circle r="7" fill="none" stroke="${BASE_RED}" stroke-width="3"/>${[[-1,-1],[1,-1.4],[-1.6,.2],[1.5,.4],[.2,-1.8]].map(([x,y],i)=>`<line x1="0" y1="0" x2="${(x*3).toFixed(1)}" y2="${(y*3).toFixed(1)}" stroke="${BONE}" stroke-width="2.2" stroke-linecap="round" style="--dx:${x*22}px;--dy:${y*22+8}px;--r:${(i%2?1:-1)*120}deg"/>`).join('')}</g><g class="crack" transform="translate(16 6)"><circle r="7" fill="none" stroke="${BASE_RED}" stroke-width="3"/>${[[-1,-1],[1,-1.4],[-1.6,.2],[1.5,.4],[.2,-1.8]].map(([x,y],i)=>`<line x1="0" y1="0" x2="${(x*3).toFixed(1)}" y2="${(y*3).toFixed(1)}" stroke="${BONE}" stroke-width="2.2" stroke-linecap="round" style="--dx:${x*22}px;--dy:${y*22+8}px;--r:${(i%2?1:-1)*120}deg"/>`).join('')}</g>
</g>
</g></svg>`,
  init(r){
    const tines = [];
    [['b0',1],['b1',-1]].forEach(([k,side])=>{
      const p = $(r,k), L = p.getTotalLength();
      TF.forEach((f,j)=>{
        const a = p.getPointAtLength(f*L), b = p.getPointAtLength(Math.min(L, f*L+1));
        let tx = b.x-a.x, ty = b.y-a.y; const m = Math.hypot(tx,ty) || 1; tx/=m; ty/=m;
        const ang = side*62*Math.PI/180, dx = tx*Math.cos(ang)-ty*Math.sin(ang), dy = tx*Math.sin(ang)+ty*Math.cos(ang), len = TL[j];
        const cx = a.x + dx*len*.55 - side*len*.12, cy = a.y + dy*len*.55 - len*.1;
        tines.push(`M${a.x.toFixed(1)} ${a.y.toFixed(1)} Q${cx.toFixed(1)} ${cy.toFixed(1)} ${(a.x+dx*len).toFixed(1)} ${(a.y+dy*len).toFixed(1)}`);
      });
    });
    tines.forEach((d,i)=>set(r,'t'+i,'d',d));
    const full = side => `<g fill="none" stroke="${BONE}" stroke-linecap="round"><path data-w="b" d="${side?RB:LB}"/>${tines.slice(side*3, side*3+3).map(d=>`<path data-w="t" d="${d}"/>`).join('')}</g>`;
    $(r,'oL').innerHTML = full(0); $(r,'oR').innerHTML = full(1);
    $(r,'spirit').innerHTML = `<g fill="none" stroke="${RED}" stroke-linecap="round" style="filter:drop-shadow(0 0 5px var(--red)) drop-shadow(0 0 14px var(--red))">${[LB,RB].map(d=>`<path class="spb" d="${d}" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`).join('')}${tines.map(d=>`<path class="spt" d="${d}" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`).join('')}</g>`;
  },
  draw(r, st){
    const { p: g, lv } = st, bw = 7 + 1.5*Math.min(lv-1,5);
    const k = 1 + .04*Math.min(lv-1,4), ok = 1 + .04*Math.min(Math.max(lv-2,0),4), owb = 7 + 1.5*Math.min(Math.max(lv-2,0),5);
    const sc = s => `translate(0 6) scale(${s}) translate(0 -6)`;
    set(r,'ant','transform',sc(k));
    for (const s of ['oL','oR']){ set(r,s,'transform',sc(ok)); $(r,s).querySelectorAll('path').forEach(p=>p.setAttribute('stroke-width', p.dataset.w==='b' ? owb : owb*.75)); }
    if (r.classList.contains('snap')) for (const k of ['b0','b1','t0','t1','t2','t3','t4','t5']){ const e = $(r,k); e.getAnimations().forEach(a=>a.cancel()); e._v = 100; e.style.strokeDashoffset = '100px'; }
    const px = v => `${v.toFixed(1)}px`;
    /* the first 8% of each beam is hidden behind the skull, so growth starts where the antler leaves the bone: every session shows */
    const HIDE = 8, vis = x => HIDE + (100 - HIDE) * x;
    const g0 = $(r,'b0')._v === undefined ? g : Math.max(0, (100 - $(r,'b0')._v - HIDE) / (100 - HIDE)), grew = MODE === 'turn' && !RM && g > g0;
    for (const b of ['b0','b1']){ grow($(r,b),'strokeDashoffset',100 - vis(g),px); set(r,b,'stroke-width',bw); }
    for (const n of ['n0','n1']){ const e = $(r,n); e.setAttribute('stroke-width', bw+1); if (!grew) continue; const seg = `${(vis(g)-vis(g0)).toFixed(1)} 300`; e.setAttribute('stroke-dasharray', seg); e.setAttribute('stroke-dashoffset', (-vis(g0)).toFixed(1)); e.animate([{strokeDasharray:'0 300'},{strokeDasharray:seg}],{duration:DRAW,easing:'cubic-bezier(.3,.1,.3,1)',fill:'backwards'}); e.animate([{opacity:0},{opacity:1,offset:.08},{opacity:1,offset:.42},{opacity:.8,offset:.6},{opacity:0,offset:.8},{opacity:0}],{duration:TURN}); }
    for (let i=0;i<6;i++){ const f = TF[i%3], e = $(r,'t'+i), was = e._v, to = g >= f+.04 ? 0 : 100; grow(e,'strokeDashoffset', to, px); set(r,'t'+i,'stroke-width',bw*.75); if (grew && was === 100 && to === 0) e.animate([{stroke:RED},{stroke:RED,offset:.45},{stroke:BONE}],{duration:1100,delay:Math.round(DRAW*.3),fill:'backwards'}); }
    if (MODE === 'turn' && !RM) $(r,'maw').animate([{opacity:0},{opacity:0,offset:.5},{opacity:1,offset:.6},{opacity:1,offset:.86},{opacity:0}],{duration:TURN});
    if (MODE === 'turn' && !RM) $(r,'mand').animate([{transform:'none'},{transform:'none',offset:.5,easing:'cubic-bezier(.2,.9,.3,1)'},{transform:'translateY(17px)',offset:.62},{transform:'translateY(17px)',offset:.84,easing:'ease-in'},{transform:'none'}],{duration:TURN});
    if (MODE === 'turn' && !RM) $(r,'fig').animate([{transform:'none'},{transform:'none',offset:DRAWN,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'translateY(6px) scale(.97)',offset:WIND,easing:'linear'},{transform:'translateY(6px) scale(.97)',offset:WIND+.02,easing:'cubic-bezier(.7,0,1,.6)'},{transform:'translateY(-9px) scale(1.05)',offset:.62,easing:'cubic-bezier(.2,.6,.4,1)'},{transform:'translateY(2px)',offset:.75},{transform:'none'}],{duration:TURN});
    const lvl = $(r,'lv'); lvl.textContent = NUM(lv); lvl.setAttribute('font-size', NUM(lv).length > 2 ? 7.5 : 11);
  } },
{ devour: r => { const sc = $(r,'sc'), cur = getComputedStyle(sc).transform, base = cur === 'none' ? '' : cur + ' ';
    /* the bite spin drifts slowly under "Adapted" (about 30 degrees a second): the devour carries that on and only speeds up */
    const at = (f, deg, sc0, o = 1) => ({ offset: f, transform: `${base}rotate(${deg.toFixed(1)}deg) scale(${sc0})`, opacity: o });
    sc.animate(holdFor([at(0, 0, 1), at(.25, 24, .86), at(.5, 130, .62), at(.75, 520, .34), at(.9, 900, .14, 1), at(1, 1250, .04, 0)]),{duration:DRAIN_MS+REVEAL_MS+400,easing:'linear'}); },
  reset: (r, st) => { if (RM) return; const sc = $(r,'sc'); sc.getAnimations().forEach(a=>a.cancel());
    sc.animate([{scale:'.55',opacity:0},{scale:'.92',opacity:1,offset:.25},{scale:'1',opacity:1}],{duration:1400,easing:'cubic-bezier(.2,.7,.3,1)'});
    snakeEase(r, 20 + 360*st.cyc, H0 + 360*st.cyc, 1700, 350); },
  adapt: r => $(r,'spin').animate([{transform:'rotate(0deg)',easing:'cubic-bezier(.4,0,.6,1)'},{transform:'rotate(-14deg)',offset:.08,easing:'cubic-bezier(.5,0,1,1)'},{transform:'rotate(40deg)',offset:.16,easing:'cubic-bezier(.3,.5,.4,1)'},{transform:'rotate(680deg)',offset:SPUN,easing:'linear'},{transform:'rotate(720deg)'}],{duration:ADAPT_MS}), seed:`<circle r="40" fill="${BASE_RED}" stroke="none"/><circle r="40" fill="none" stroke="#0c0c0e" stroke-width="3" opacity=".5"/><ellipse class="slit" rx="7" ry="33" fill="#0c0c0e" stroke="none"/><circle cx="13" cy="-16" r="5" fill="#fff" opacity=".8" stroke="none"/><defs><clipPath id="eyec"><circle r="40"/></clipPath></defs><g clip-path="url(#eyec)" stroke="none"><g class="lid lt"><rect x="-44" y="-86" width="88" height="44" fill="#8e8068"/><path d="M-44 -42 H44" stroke="#2b2219" stroke-width="3"/></g><g class="lid lb"><rect x="-44" y="42" width="88" height="44" fill="#6b604f"/><path d="M-44 42 H44" stroke="#2b2219" stroke-width="3"/></g></g>`, still:true, lvInHeart:true, kick:'Ouroboros, the serpent eating its tail', name:'Ouroboros', verb:'moved',
  desc:'The serpent grows longer round the ring with every stronger session, slithering on round the ring, jaws snapping. When it bites its own tail you have adapted: it devours itself, coiling tighter and tighter down into its eye, and is reborn to grow again, the ring wider.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><defs><clipPath id="obc"><path data-k="bc"/></clipPath><clipPath id="obtg"><path d="${poly([[9,-40],[95,-40],[95,40],[9,40]])}"/></clipPath><clipPath id="obmc"><path data-k="mcl" d="${ABOVEJAW}"><animateTransform data-k="jaw2" attributeName="transform" type="rotate" additive="sum" values="0 ${HINGE};24 ${HINGE};24 ${HINGE};0 ${HINGE}" keyTimes="0;.32;.5;.6" dur="${TURN/1000}s" begin="indefinite" fill="remove"/></path></clipPath>${SKIN_DEFS}</defs>
<g class="mvs piv" data-k="sc"><circle r="150" fill="none"/><g class="breathe piv"><circle r="150" fill="none"/><g class="piv" data-k="spin"><circle r="150" fill="none"/>
<circle r="${R}" fill="none" stroke="${DIM}" stroke-width="2" stroke-dasharray="3 9"/>
<circle class="ghost" r="${R}" fill="none" stroke="#cbbfa6" stroke-width="20" opacity="0"/>
<g class="piv" data-k="snk"><circle r="150" fill="none"/><g class="piv" data-k="hdA"><circle r="150" fill="none"/><g data-k="pA" class="pitch">${HEAD_A}</g></g>
<path data-k="bd" fill="url(#obg)"/>
<g clip-path="url(#obc)"><g data-k="skin"><circle r="${R}" fill="none" stroke="url(#obs)" stroke-width="40"/><use href="#obd"/><circle r="${R-9}" fill="none" stroke="#c9bea6" stroke-width="1.2" stroke-dasharray="1.2 3.2"/>${SN_TIERS()}</g></g>
<g class="piv" data-k="hd"><circle r="150" fill="none"/><g data-k="pB" class="pitch">${HEAD_B}</g></g></g>
</g></g></g><text data-k="lv" y="12" text-anchor="middle" font-family="Grenze,serif" font-size="34" font-weight="700" fill="${BASE_RED}">I</text></svg>`,
  draw(r, st){ const { p, lv, cyc } = st, th = H0 + (360-H0)*p; if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; } snakeTo(r, th+360*cyc); const bite = p >= 1, jt = bite ? `rotate(24 ${HINGE})` : 'rotate(0)', pt0 = bite ? `rotate(${-PITCH} 0 ${-R})` : 'rotate(0)'; set(r,'pA','transform', pt0); set(r,'pB','transform', pt0); set(r,'jawg','transform', jt); set(r,'mcl','transform', bite ? `${pt0} ${jt}` : 'rotate(0)'); if (MODE === 'turn' && !RM){ $(r,'jaw').beginElement(); $(r,'jaw2').beginElement(); } tf(r,'sc',`scale(${(.86+.035*Math.min(lv-1,4)).toFixed(3)})`); set(r,'tg','opacity', p >= 1 ? 0 : 1); snakeBands(r, lv); $(r,'lv').textContent = NUM(lv); } },
];

/* sound: synthesised in the page with Web Audio (no files), each cue on the same beat as the motion it belongs to.
   Every mascot has its own musical world (see "worlds of sound" below), its own place in the stereo field, and they share
   one space (a generated reverb). The sounds must lift the user up: epic, rising, musical. */
const SFX = (() => {
  let ctx = null, out = null, noise = null, on = true; const chans = {};
  on = CFG.sound;
  /* LOUD evens them out (measured peaks: the wheel's bells and drums ran three times louder than the pipes) */
  const SHELF = { wheel: { f:3000, db:0 }, tri: { f:2500, db:-12 }, stag: { f:3000, db:0 }, snake: { f:2200, db:-15 }, spiral: { f:2600, db:-10 }, oak: { f:2600, db:-9 }, maze: { f:2600, db:-9 }, torc: { f:2600, db:-8 }, rose: { f:2400, db:-11 }, tetra: { f:1500, db:-12 }, dna: { f:2400, db:-9 } };
  const PAN = { wheel: -.55, tri: -.18, stag: .18, snake: .55, spiral: -.36, oak: .36, maze: -.72, torc: .72, rose: -.08, tetra: .08, dna: .27 }, WET = { wheel: .4, tri: .35, stag: .35, snake: .3, spiral: .38, oak: .38, maze: .45, torc: .4, rose: .36, tetra: .36, dna: .42 }, LOUD = { wheel: .5, tri: 1.08, stag: .75, snake: 1.25, spiral: 1.13, oak: 1.45, maze: 2.1, torc: 2.25, rose: .76, tetra: .74, dna: 1.42 };
  function space(){ const n = ctx.sampleRate * 2.8, ir = ctx.createBuffer(2, n, ctx.sampleRate);
    for (let ch = 0; ch < 2; ch++){ const d = ir.getChannelData(ch); for (let i = 0; i < n; i++) d[i] = (Math.random()*2 - 1) * (1 - i/n) ** 3.2; }
    const cv = ctx.createConvolver(); cv.buffer = ir; return cv; }
  function open(){
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC){ console.warn('this browser has no Web Audio: sound is off'); on = false; return false; }
    ctx = new AC(); const comp = ctx.createDynamicsCompressor(); comp.threshold.value = -14; comp.ratio.value = 4; comp.attack.value = .004;
    /* a limiter after the compressor: with ten mascots on "Results up on all" the sum ran past full scale; single sounds stay under it */
    const lim = ctx.createDynamicsCompressor(); lim.threshold.value = -3; lim.knee.value = 0; lim.ratio.value = 20; lim.attack.value = .001; lim.release.value = .1;
    /* the Web Audio compressor adds make-up gain (about +1.7 dB at these settings); the trim takes it back off */
    const trim = ctx.createGain(); trim.gain.value = .82;
    out = ctx.createGain(); out.gain.value = 1; out.connect(comp); comp.connect(lim); lim.connect(trim); trim.connect(ctx.destination);
    noise = ctx.createBuffer(1, ctx.sampleRate*2, ctx.sampleRate); const d = noise.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random()*2 - 1;
    const verb = space(); verb.connect(out);
    /* a high shelf per voice takes the edge off the jingles and hiss (the pandeireta, the sistrum), which were too strident; measured, it brings the loudest
       moment above 2.5 kHz of the triskele and serpent down to about the wheel's */
    for (const k of Object.keys(PAN)){ const g = ctx.createGain(), p = ctx.createStereoPanner(), s = ctx.createGain(), sh = ctx.createBiquadFilter(); g.gain.value = LOUD[k]; p.pan.value = PAN[k]; s.gain.value = WET[k]; sh.type = 'highshelf'; sh.frequency.value = SHELF[k].f; sh.gain.value = SHELF[k].db; g.connect(sh); sh.connect(p); p.connect(out); p.connect(s); s.connect(verb); chans[k] = g; }
    return true;
  }
  /* an open audio output keeps a phone's sound hardware awake: it rests once nothing has sounded for longer than the longest
     sound, and the next one wakes it */
  let rest = 0; const REST_MS = 30000;
  const ready = () => { if (!on || document.hidden) return false; if (!ctx && !open()) return false;
    clearTimeout(rest); rest = setTimeout(() => ctx.suspend(), REST_MS);
    if (ctx.state === 'suspended') ctx.resume().catch(e => console.warn('the browser kept sound blocked', e)); return true; };
  const T = at => ctx.currentTime + Math.max(0, at)/1000;
  /* building blocks; at is ms from now, times inside the options are seconds */
  function amp(dst, at, { a = .004, hold = 0, dec = .3, peak = .2 }){ const g = ctx.createGain(), t = T(at); g.gain.setValueAtTime(.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + a); if (hold) g.gain.setValueAtTime(peak, t + a + hold); g.gain.exponentialRampToValueAtTime(.0001, t + a + hold + dec); g.connect(dst); return [g, t, a + hold + dec]; }
  function osc(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, o), v = ctx.createOscillator(); v.type = o.type || 'sine'; v.frequency.setValueAtTime(f, t); if (o.to) v.frequency.exponentialRampToValueAtTime(o.to, t + (o.glide ?? d)); v.connect(g); v.start(t); v.stop(t + d + .05); return v; }
  function noiseIn(t, d){ const s = ctx.createBufferSource(); s.buffer = noise; s.loop = true; s.start(t, Math.random()*1.5); s.stop(t + d + .05); return s; }
  function air(dst, at, o = {}){ const [g, t, d] = amp(dst, at, o), fl = ctx.createBiquadFilter(); fl.type = o.kind || 'bandpass'; fl.Q.value = o.q ?? 1; fl.frequency.setValueAtTime(o.f || 1000, t); if (o.to) fl.frequency.exponentialRampToValueAtTime(o.to, t + (o.sweep ?? d)); noiseIn(t, d).connect(fl); fl.connect(g); return fl; }
  /* FM: inharmonic ratios give struck metal */
  function fm(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, o), c = ctx.createOscillator(), m = ctx.createOscillator(), mg = ctx.createGain();
    c.frequency.value = f; m.frequency.value = f * (o.ratio || 1.4); mg.gain.setValueAtTime(f * (o.index || 4), t); mg.gain.exponentialRampToValueAtTime(f*.02 + .01, t + (o.idec || d)); m.connect(mg); mg.connect(c.frequency); c.connect(g); [c, m].forEach(x => { x.start(t); x.stop(t + d + .05); }); }
  /* a plucked string: bright attack, darkening as it rings */
  function pluck(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a: .002, dec: 1.4, peak: .1 }, o)), v = ctx.createOscillator(), fl = ctx.createBiquadFilter();
    v.type = 'sawtooth'; v.frequency.value = f; fl.type = 'lowpass'; fl.Q.value = 3; fl.frequency.setValueAtTime(f*10, t); fl.frequency.exponentialRampToValueAtTime(f*1.1, t + d*.6); v.connect(fl); fl.connect(g); v.start(t); v.stop(t + d + .05); }
  /* a throat: a buzzing source through vowel formants, with a wobble; for the stag's bellow */
  function throat(dst, at, f, to, o = {}){ const [g, t, d] = amp(dst, at, o), v = ctx.createOscillator(), w = ctx.createOscillator(), wg = ctx.createGain();
    v.type = 'sawtooth'; v.frequency.setValueAtTime(f, t); v.frequency.exponentialRampToValueAtTime(to, t + d); w.frequency.value = o.wob || 6; wg.gain.value = f*.035; w.connect(wg); wg.connect(v.frequency);
    (o.forms || [[420,1],[1050,.55],[2500,.25]]).forEach(([ff, k]) => { const b = ctx.createBiquadFilter(), bg = ctx.createGain(); b.type = 'bandpass'; b.frequency.value = ff; b.Q.value = 7; bg.gain.value = k * 3; v.connect(b); b.connect(bg); bg.connect(g); });
    [v, w].forEach(x => { x.start(t); x.stop(t + d + .05); }); }
  /* a death scream: a voice (two rough, detuned buzzing sources plus rasping breath) through vowel formants, shoved through distortion.
     Its pitch follows pts ([[s, Hz], ...]: a fast shriek up, a long falling, dying tail), its vibrato widens as it breaks, and its vowel closes
     (forms to formsTo, "aah" to "ohh") as the life goes out of it */
  function scream(dst, at, o){ const pts = o.pts, dur = pts[pts.length - 1][0], sh = shaper(dst, o.dist ?? 3);
    const [g, t] = amp(sh, at, { a:.03, hold:dur*.35, dec:dur*.65, peak:o.peak ?? .1 }), vib = ctx.createOscillator(), vg = ctx.createGain(), src = ctx.createGain();
    vib.frequency.value = o.wob ?? 7; vg.gain.setValueAtTime(pts[0][1]*.008, t); vg.gain.linearRampToValueAtTime(pts[0][1]*.07, t + dur); vib.connect(vg);
    [[1, 'sawtooth', .6], [1.012, 'sawtooth', .35], [.5, 'square', .15]].forEach(([m, ty, k]) => { const v = ctx.createOscillator(), vk = ctx.createGain(); v.type = ty; vk.gain.value = k;
      v.frequency.setValueAtTime(pts[0][1]*m, t); pts.slice(1).forEach(([ps, f]) => v.frequency.exponentialRampToValueAtTime(f*m, t + ps)); vg.connect(v.frequency); v.connect(vk); vk.connect(src); v.start(t); v.stop(t + dur + .1); });
    const rasp = ctx.createGain(); rasp.gain.value = o.rasp ?? .25; noiseIn(t, dur).connect(rasp); rasp.connect(src);
    o.forms.forEach(([ff, k], i) => { const b = ctx.createBiquadFilter(), bg = ctx.createGain(), to = (o.formsTo || o.forms)[i][0]; b.type = 'bandpass'; b.Q.value = 6;
      b.frequency.setValueAtTime(ff, t); b.frequency.exponentialRampToValueAtTime(to, t + dur); bg.gain.value = k*3.2; src.connect(b); b.connect(bg); bg.connect(g); });
    vib.start(t); vib.stop(t + dur + .1); }
  /* noise that travels round the stereo field faster and faster: wind round a vortex */
  function swirl(dst, at, o = {}){ const p = ctx.createStereoPanner(); p.connect(dst); const [g, t, d] = amp(p, at, o), fl = ctx.createBiquadFilter(), l = ctx.createOscillator(), lg = ctx.createGain();
    fl.type = 'bandpass'; fl.Q.value = o.q || 3; fl.frequency.setValueAtTime(o.f || 400, t); fl.frequency.exponentialRampToValueAtTime(o.to || 2400, t + d);
    l.frequency.setValueAtTime(o.rate || 1, t); l.frequency.exponentialRampToValueAtTime(o.rateTo || 9, t + d); lg.gain.value = .9; l.connect(lg); lg.connect(p.pan);
    noiseIn(t, d).connect(fl); fl.connect(g); l.start(t); l.stop(t + d + .05); }
  /* noise pulsing at a rate: scales sliding, a rattle */
  function pulse(dst, at, o = {}){ const [g, t, d] = amp(dst, at, o), fl = ctx.createBiquadFilter(), m = ctx.createGain(), l = ctx.createOscillator(), lg = ctx.createGain();
    fl.type = o.kind || 'bandpass'; fl.Q.value = o.q ?? 1.2; fl.frequency.value = o.f || 3500; m.gain.value = .5; l.type = o.shape || 'sine'; l.frequency.setValueAtTime(o.rate || 4, t); if (o.rateTo) l.frequency.exponentialRampToValueAtTime(o.rateTo, t + d); lg.gain.value = .5; l.connect(lg); lg.connect(m.gain);
    noiseIn(t, d).connect(fl); fl.connect(m); m.connect(g); l.start(t); l.stop(t + d + .05); }
  const crackle = (dst, at, dur, n, f = 2500, peak = .12) => { for (let i = 0; i < n; i++) air(dst, at + Math.random()*dur, { kind: 'highpass', f: f*(.7 + Math.random()*.8), dec: .006 + Math.random()*.014, peak: peak*(.3 + Math.random()*.7) }); };
  /* when a spinning figure passes each step (a spoke, an arm), read off its own animation curve: the clicks speed up and slow down with it */
  /* [time, angle, easing of the segment that ends here], copied from the figures' adapt keyframes */
  const WHEEL_SPIN = [[0,0],[.1,-26,bez(.4,0,.6,1)],[.14,-26,x=>x],[SPUN,1094,bez(.2,.7,.4,1)],[SPUN + .08,1080,bez(.42,0,.58,1)],[1,1080,x=>x]];
  const TRI_SPIN = [[0,0],[.1,-26,bez(.4,0,.6,1)],[.14,-26,x=>x],[SPUN,1080,bez(.45,0,.3,1)],[1,1120,x=>x]];
  function passes(step, dur, SPIN = WHEEL_SPIN){ const at = u => { let i = 1; while (i < SPIN.length - 1 && u > SPIN[i][0]) i++; const [u0, a0] = SPIN[i-1], [u1, a1, e] = SPIN[i]; return a0 + (a1 - a0) * e((u - u0)/(u1 - u0)); };
    const ts = []; let prev = Math.floor(at(0)/step); for (let k = 1; k <= 400; k++){ const u = k/400, n = Math.floor(at(u)/step); if (n !== prev){ ts.push(u*dur); prev = n; } } return ts; }
  const hz = (root, semi) => root * 2 ** (semi/12);
  /* ---- worlds of sound. Each mascot owns its instruments, its scale and its place in the stereo field; nothing is shared,
     so no two sound alike. Each session climbs its own scale (so a cycle audibly builds), the big moments are fanfares.
       wheel   : Japanese temple. o-daiko drums, a bonshō temple bell, a shō reed chord, the iron ratchet. Scale: in (D Eb G A Bb).
       triskele: Galician percussion (tarrañolas clappers with the motion, pandeireta, bombo), a wire-strung harp on the impact, and the gaita when "Adapted" lands. Scale: D mixolydian.
       stag    : primal. A carnyx war horn (a distorted bronze growl), tribal war drums, a roar, bone rattles. Scale: D minor pentatonic, low.
       serpent : the alchemists' ouroboros, Greek, Egyptian and medieval European. A hurdy-gurdy (buzzing drone and melody),
                 a lyre, an Egyptian sistrum rattle, a frame drum, a low monks' chant. Scale: D phrygian.
       spiral  : Galician. A requinta (wooden fife, kept low and round), the cunchas (scallop shells rubbed together), a struck stone. Scale: D dorian.
       oak     : Galician. An ocarina, the oak's leaves rustling, the pandeiro (square frame drum, muffled), the trunk's creak. Scale: D major pentatonic.
       (instruments and scales below, with the new mascots' kit) */
  const IN = [0,1,5,7,8,12,13,17,19,20,24], MIX = [0,2,4,5,7,9,10,12,14,16,17,19,21,22,24], MINP = [0,3,5,7,10,12,15,17,19,22,24], PHRY = [0,1,3,5,7,8,10,12,13,15,17,19,20,22,24];
  const D3 = 146.83, deg = (sc, i) => sc[Math.max(0, Math.min(sc.length - 1, i))], stepAt = (sc, p, span = 7) => deg(sc, Math.round(p*span));
  function shaper(dst, k){ const ws = ctx.createWaveShaper(), n = 1024, cv = new Float32Array(n); for (let i = 0; i < n; i++){ const x = i/(n-1)*2 - 1; cv[i] = Math.tanh(k*x)/Math.tanh(k); } ws.curve = cv; ws.oversample = '2x'; ws.connect(dst); return ws; }
  const lfo = (t, d, rate, depth, param) => { const l = ctx.createOscillator(), lg = ctx.createGain(); l.frequency.value = rate; lg.gain.value = depth; l.connect(lg); lg.connect(param); l.start(t); l.stop(t + d + .05); };
  /* a big drum: pitch drop, skin, and a touch of drive */
  function drum(dst, at, f = 60, peak = .6, dec = .7){ peak *= .55; const sh = shaper(dst, 1.6); osc(sh, at, f*2.6, { dec, peak, to:f, glide:.06 }); osc(sh, at, f*5, { type:'triangle', dec:.05, peak:peak*.3, to:f*2 }); air(dst, at, { kind:'lowpass', f:900, dec:.09, peak:peak*.45 }); }
  /* a temple bell: inharmonic partials, beating pairs, a long ring */
  function bell(dst, at, f, o = {}){ const dec = o.dec || 3, pk = (o.peak || .08)*1.7; [[.5,1,1],[1,.8,.85],[1.19,.55,.6],[1.56,.4,.5],[2,.45,.45],[2.51,.25,.35],[2.66,.22,.3],[3.01,.18,.25],[4.1,.1,.2]].forEach(([r, a, dd]) => { osc(dst, at, f*r, { a:.002, dec:dec*dd, peak:pk*a }); osc(dst, at, f*r + 1.3, { a:.002, dec:dec*dd, peak:pk*a*.6 }); }); air(dst, at, { f:f*3, q:4, dec:.03, peak:pk*1.2 }); }
  /* the shō: a cluster of high reeds blooming slowly */
  function sho(dst, at, root, o = {}){ [0,2,7,9,12,14].forEach((i, n) => { const f = hz(root*4, i); osc(dst, at + n*15, f, { a:o.a ?? .5, hold:o.hold ?? .4, dec:o.dec ?? .6, peak:(o.peak ?? .018)*2 }); osc(dst, at + n*15, f*1.004, { type:'triangle', a:o.a ?? .5, hold:o.hold ?? .4, dec:o.dec ?? .6, peak:(o.peak ?? .018)*1.2 }); }); }
  /* the hurdy-gurdy: a drone with the rhythmic buzz of its dog bridge */
  function gurdy(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.12, hold:.6, dec:.4 }, o, { peak:(o.peak ?? .05)*1.8 })), bp = ctx.createBiquadFilter(), m = ctx.createGain(); bp.type = 'bandpass'; bp.frequency.value = 1100; bp.Q.value = .9; m.gain.value = .6; bp.connect(m); m.connect(g); lfo(t, d, o.buzz || 11, .4, m.gain);
    [[f,1],[f/2,.7],[f*1.5,.4]].forEach(([ff, k]) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.type = 'sawtooth'; v.frequency.value = ff; vg.gain.value = k; v.connect(vg); vg.connect(bp); v.start(t); v.stop(t + d + .05); }); }
  /* the carnyx: a bronze war horn, a growl that rises into its note */
  function carnyx(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.06, hold:.35, dec:.45 }, o, { peak:(o.peak ?? .06)*1.7 })), bp = ctx.createBiquadFilter(), lp = ctx.createBiquadFilter(); bp.type = 'bandpass'; bp.frequency.value = 650; bp.Q.value = .8; lp.type = 'lowpass'; lp.frequency.value = 2600; bp.connect(lp); lp.connect(g); const sh = shaper(bp, 3.5);
    [0, 9].forEach(c => { const v = ctx.createOscillator(); v.type = 'sawtooth'; v.detune.value = c; v.frequency.setValueAtTime(f*.82, t); v.frequency.exponentialRampToValueAtTime(f, t + .09); lfo(t + .1, d, 6.5, f*.012, v.frequency); v.connect(sh); v.start(t); v.stop(t + d + .05); }); }
  /* Galician gaita. A bagpipe never stops: the ronco (one bass drone, two octaves under the tonic) and the chanter sound
     continuously, the chanter's pitch is dead steady (no vibrato), and notes are parted only by quick grace notes or by the
     Galician picado (the chanter closed for a moment, a crisp staccato). The ronco groans up into pitch when the bag fills
     and, with dying, sags with the squawk of a bag running out of air. */
  const GAITA = 293.66;
  /* the gaita's reed tone: a conical-bore chanter has strong, smoothly falling harmonics (a warm, round reed sound), not the raw buzz of a
     sawtooth or square wave; one wave shape, built once per audio context, shared by the ronco (drone) and the chanter */
  const reed = () => ctx.reedWave || (ctx.reedWave = (() => { const n = 24, re = new Float32Array(n), im = new Float32Array(n);
    for (let k = 1; k < n; k++) im[k] = Math.exp(-(k - 1)*.32) * (k % 2 ? 1 : .8); return ctx.createPeriodicWave(re, im); })());
  /* breath in the bag: a little filtered air under the reed, which takes the synthetic edge off */
  const breath = (dst, t, d, f, pk) => { const fl = ctx.createBiquadFilter(), g = ctx.createGain(); fl.type = 'bandpass'; fl.frequency.value = f; fl.Q.value = 1.5; g.gain.value = pk; noiseIn(t, d).connect(fl); fl.connect(g); g.connect(dst); };
  function ronco(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.3, hold:.8, dec:.4 }, o, { peak:(o.peak ?? .04)*.8 })), lp = ctx.createBiquadFilter();
    lp.type = 'lowpass'; lp.frequency.value = 650; lp.Q.value = .5; lp.connect(g);
    [1, 1.004].forEach((m, i) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.setPeriodicWave(reed()); vg.gain.value = i ? .35 : .65;
      v.frequency.setValueAtTime(f*m*.9, t); v.frequency.exponentialRampToValueAtTime(f*m, t + .45); if (o.dying){ v.frequency.setValueAtTime(f*m, t + d - .5); v.frequency.exponentialRampToValueAtTime(f*m*.86, t + d); }
      v.connect(vg); vg.connect(lp); v.start(t); v.stop(t + d + .05); }); }
  /* the chanter plays a whole phrase on one breath: notes = [[ms, semitones over the tonic, 'g' grace from above | 'p' picado]].
     Warm and mid-range: a soft swell as the bag fills, the reed wave through a gentle lowpass and one mild body resonance, with breath */
  function gaita(dst, at, notes, o = {}){ const len = o.len || ((notes[notes.length - 1][0] + 400)/1000), root = o.root || GAITA;
    const [g, t, d] = amp(dst, at, { a:.09, hold:len, dec:o.dying ? .35 : .25, peak:(o.peak ?? .05)*.85 }), art = ctx.createGain(), body = ctx.createBiquadFilter(), lp = ctx.createBiquadFilter();
    body.type = 'peaking'; body.frequency.value = 1000; body.gain.value = 3; body.Q.value = 1; lp.type = 'lowpass'; lp.frequency.value = 2600; lp.Q.value = .6;
    art.connect(body); body.connect(lp); lp.connect(g); breath(art, t, d, 1800, .05);
    const v = ctx.createOscillator(); v.setPeriodicWave(reed()); v.connect(art);
    notes.forEach(([ms, semi, kind]) => { const ft = t + ms/1000, f = hz(root, semi);
      if (kind === 'g') v.frequency.setValueAtTime(hz(root, semi + 2), ft - .03); v.frequency.setValueAtTime(f, ft);
      if (kind === 'p'){ art.gain.setValueAtTime(1, ft - .03); art.gain.linearRampToValueAtTime(.25, ft - .02); art.gain.setValueAtTime(.25, ft - .006); art.gain.linearRampToValueAtTime(1, ft); } });
    if (o.dying){ const lf = hz(root, notes[notes.length - 1][1]); v.frequency.setValueAtTime(lf, t + d - .4); v.frequency.exponentialRampToValueAtTime(lf * .84, t + d); }
    v.start(t); v.stop(t + d + .05); }
  /* the bombo (the Galician bass drum) */
  const bombo = (dst, at, pk = .6) => drum(dst, at, 52, pk*.45, .7);
  const frame = (dst, at, pk = .35) => { pk *= .7; osc(dst, at, 90, { dec:.4, peak:pk, to:58 }); air(dst, at, { f:260, q:1, dec:.12, peak:pk*.45 }); };
  /* the sistrum: an Egyptian rattle of metal discs, shaken n times */
  const sistrum = (dst, at, n = 6, gap = 45, pk = .05) => { pk *= 1.5; for (let i = 0; i < n; i++){ const t0 = at + i*gap + Math.random()*10; [3150, 4730, 6210].forEach(f => osc(dst, t0, f*(.97 + Math.random()*.06), { dec:.12 + Math.random()*.1, peak:pk*(.5 + Math.random()*.5) })); air(dst, t0, { kind:'highpass', f:5000, dec:.05, peak:pk*.8 }); } };
  const lyre = (dst, at, f, pk = .06) => pluck(dst, at, f, { dec:1.8, peak:pk*1.6 });
  const chant = (dst, at, f, o = {}) => [[1,1],[1.5,.7],[2,.5]].forEach(([r, k], n) => throat(dst, at + n*20, f*r, f*r*1.002, Object.assign({ a:.4, hold:.9, dec:.8, peak:.06*k, wob:4.5, forms:[[400,1],[800,.5],[2600,.15]] }, o)));
  const roar = (dst, at, from, to, o = {}) => { const sh = shaper(dst, 2.5); throat(sh, at, from, to, Object.assign({ a:.25, hold:1.1, dec:.8, peak:.16, wob:5 }, o)); air(dst, at, { f:700, to:1400, q:1.2, a:.3, hold:(o.hold ?? 1.1), dec:.8, peak:.06 }); };
  const ratchet = (dst, times, f = 1600, pk = .09) => times.forEach((ms, i) => { fm(dst, ms, f + Math.min(i, 30)*35, { ratio:2.1, index:3, dec:.05, peak:pk }); air(dst, ms, { kind:'highpass', f:3200, dec:.018, peak:pk }); });
  /* Galician and Celtic percussion and the wire-strung harp, for the triskele: the tarrañolas (wooden clappers, clicking with the spiral's motion
     the way the wheel's ratchet does), the pandeireta (jingle tambourine) and the clàrsach (a bright, long-ringing wire-strung harp) */
  const tarranolas = (dst, times, pk = .06) => times.forEach((ms, i) => { const k = pk*(.8 + Math.random()*.4); osc(dst, ms, 1050 + (i % 2)*180, { type:'triangle', dec:.035, peak:k, to:900 }); air(dst, ms, { f:2300, q:3, dec:.025, peak:k*1.3 }); });
  const pandeireta = (dst, at, pk = .05) => { for (let j = 0; j < 4; j++){ const t0 = at + j*9 + Math.random()*6; [5200, 6900, 8300].forEach(f => osc(dst, t0, f*(.97 + Math.random()*.06), { dec:.09 + Math.random()*.08, peak:pk*.35 })); } air(dst, at, { kind:'highpass', f:6000, dec:.12, peak:pk }); osc(dst, at, 180, { dec:.06, peak:pk*.8, to:120 }); };
  const harp = (dst, at, f, pk = .06, dec = 2.4) => { [[1,1,1],[2,.32,.6],[3,.12,.4],[4.02,.06,.25]].forEach(([r, a, dd]) => { osc(dst, at, f*r, { type: r === 1 ? 'triangle' : 'sine', a:.002, dec:dec*dd, peak:pk*a }); osc(dst, at, f*r*1.003, { a:.002, dec:dec*dd, peak:pk*a*.4 }); }); air(dst, at, { f:f*4, q:2, dec:.02, peak:pk*.6 }); };
  const strum = (dst, at, root, semis, gap = 22, pk = .06, dec = 2.4) => semis.forEach((s, i) => harp(dst, at + i*gap, hz(root, s), pk*(1 - i*.08), dec));
  /* castro spiral: a requinta (the Galician wooden transverse fife), kept low in its range and round so it is never shrill, and the cunchas
     (two scallop shells rubbed together, high at their edges, low at the middle). Scale: D dorian */
  const DOR = [0,2,3,5,7,9,10,12,14,15,17,19,21,22,24], DS = 293.66;
  function requinta(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.035, hold:.25, dec:.35 }, o, { peak:(o.peak ?? .05)*1.2 })), lp = ctx.createBiquadFilter();
    lp.type = 'lowpass'; lp.frequency.value = Math.min(f*3, 2600); lp.Q.value = .4; lp.connect(g);
    [['sine',1,1],['triangle',2,.16],['sine',3,.05]].forEach(([ty, m, k]) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.type = ty;
      v.frequency.setValueAtTime((o.from || f)*m, t); if (o.from) v.frequency.exponentialRampToValueAtTime(f*m, t + (o.glide ?? .08)); if (o.to) v.frequency.exponentialRampToValueAtTime(o.to*m, t + d);
      lfo(t + .12, d, 5.2, f*m*.006, v.frequency); vg.gain.value = k; v.connect(vg); vg.connect(lp); v.start(t); v.stop(t + d + .05); });
    breath(lp, t, d, Math.min(f*1.5, 1800), .04); }
  const cunchas = (dst, at, ms, pk = .04, rate = 22) => pulse(dst, at, { f:1500, q:1.6, rate, rateTo: rate*1.3, shape:'square', a:.02, hold:ms/1000, dec:.08, peak:pk });
  /* a carved stone struck: the spiral's thump */
  const stone = (dst, at, pk = .5) => { osc(dst, at, 100, { dec:.2, peak:pk*.38, to:55 }); osc(dst, at, 230, { type:'triangle', dec:.05, peak:pk*.12, to:150 }); air(dst, at, { kind:'lowpass', f:600, dec:.05, peak:pk*.25 }); };
  /* carballo: an ocarina (round, pure, earthen), the oak's leaves rustling, the pandeiro (the square Galician frame drum, a muffled
     double-headed thud, no jingles) and the creak of the trunk. Scale: D major pentatonic */
  const PENT = [0,2,4,7,9,12,14,16,19,21,24], DO = 293.66;
  function ocarina(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.05, hold:.3, dec:.4 }, o, { peak:(o.peak ?? .06)*1.2 }));
    [[1,1],[2,.08],[3,.03]].forEach(([m, k]) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.frequency.setValueAtTime((o.from || f)*m, t); if (o.from) v.frequency.exponentialRampToValueAtTime(f*m, t + .1);
      if (o.to) v.frequency.exponentialRampToValueAtTime(o.to*m, t + d); lfo(t + .15, d, 4.6, f*m*.004, v.frequency); vg.gain.value = k; v.connect(vg); vg.connect(g); v.start(t); v.stop(t + d + .05); });
    breath(g, t, d, Math.min(f*2, 1600), .025); }
  const rustle = (dst, at, ms, pk = .03) => pulse(dst, at, { kind:'bandpass', f:2200, q:.7, rate:13, rateTo:19, a:.08, hold:ms/1000, dec:.25, peak:pk });
  const pandeiro = (dst, at, pk = .5) => { osc(dst, at, 140, { dec:.17, peak:pk*.32, to:88 }); air(dst, at, { f:420, q:1.2, dec:.08, peak:pk*.22 }); };
  const creak = (dst, at, ms, f = 90, to = 70, pk = .03) => { const sh = shaper(dst, 3), lp = ctx.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 700; lp.connect(sh); osc(lp, at, f, { type:'sawtooth', a:.05, hold:ms/1000*.6, dec:ms/1000*.4, peak:pk, to }); };
  /* ---- the new voices' mechanisms ---- */
  /* spiral: a whirling string toy's whirr, noise through a sweeping band, beating at a rate that quickens as it winds; and the spring letting go */
  function whirr(dst, at, ms, o = {}){ const [g, t, d] = amp(dst, at, { a: o.a ?? ms/1000*.7, hold: 0, dec: o.dec ?? .12, peak: o.peak ?? .03 }), fl = ctx.createBiquadFilter(), m = ctx.createGain(), l = ctx.createOscillator(), lg = ctx.createGain();
    fl.type = 'bandpass'; fl.Q.value = o.q ?? 4; fl.frequency.setValueAtTime(o.f || 260, t); fl.frequency.exponentialRampToValueAtTime(o.to || 700, t + d*.85);
    m.gain.value = .55; l.frequency.setValueAtTime(o.rate || 5, t); l.frequency.exponentialRampToValueAtTime(o.rateTo || 18, t + d*.85); lg.gain.value = .45; l.connect(lg); lg.connect(m.gain);
    noiseIn(t, d).connect(fl); fl.connect(m); m.connect(g); l.start(t); l.stop(t + d + .05);
    osc(dst, at, (o.f || 260)/2, { a: d*.6, dec: d*.4, peak: (o.peak ?? .03)*.45, to: (o.to || 700)/2, glide: d*.85 }); }
  function sproing(dst, at, f, pk = .05, dur = .7){ const v = osc(dst, at, f*1.5, { type:'triangle', a:.004, dec:dur, peak:pk, to:f*.75, glide:dur*.5 }); lfo(T(at), dur, 14, f*.09, v.frequency); }
  /* oak: sap rising as a run of soft water drops climbing in pitch; a leaf springing open; wood under strain (stick-slip); a woody knock */
  const sap = (dst, at, ms, n = 6, pk = .03, f0 = 240) => { for (let i = 0; i < n; i++){ const t0 = at + ms*(1 - Math.pow(1 - i/n, 1.6)), f = f0*Math.pow(1.12, i); osc(dst, t0, f, { a:.003, dec:.07, peak:pk*(.6 + .4*i/n), to:f*1.7, glide:.05 }); } };
  const leafPop = (dst, at, f, pk = .03) => { air(dst, at, { f:1100, q:1.4, a:.004, dec:.06, peak:pk*.7 }); osc(dst, at + 10, f, { a:.004, dec:.12, peak:pk, to:f*1.5, glide:.06 }); };
  const woodCreak = (dst, at, ms, rate = 22, rateTo = 48, pk = .035) => pulse(dst, at, { kind:'bandpass', f:380, q:6, rate, rateTo, shape:'square', a:.06, hold:ms/1000*.7, dec:ms/1000*.3, peak:pk });
  const trunkTok = (dst, at, pk = .5) => { osc(dst, at, 150, { dec:.18, peak:pk*.3, to:95 }); osc(dst, at, 310, { type:'triangle', dec:.07, peak:pk*.12, to:230 }); air(dst, at, { kind:'lowpass', f:500, dec:.05, peak:pk*.2 }); };
  /* labyrinth: a stone struck in a cave with its echoes; a ring of the lock passing a notch; the heart catching fire */
  const echoStone = (dst, at, f, pk = .06, dec = 1.1) => [0, 150, 300, 450].forEach((ms, i) => litho(dst, at + ms, f, pk*[1, .38, .18, .08][i], dec*(1 - i*.15)));
  const notch = (dst, at, f, pk = .03) => { osc(dst, at, f, { type:'triangle', a:.002, dec:.035, peak:pk, to:f*.8 }); air(dst, at, { kind:'lowpass', f:900, a:.002, dec:.03, peak:pk*.6 }); };
  const ignite = (dst, at, pk = .6) => { air(dst, at, { kind:'lowpass', f:180, to:700, sweep:.35, a:.25, dec:.4, peak:pk*.12 }); drum(dst, at + 300, 44, pk*.6, .9); };
  /* torc: a stylus scratching a glyph into gold; a heavy gold gong; the weight's hum as it swings; gold sliding on gold; the rim singing as it rolls */
  const scribe = (dst, at, pk = .02) => { air(dst, at, { f:2000, q:2.5, a:.01, hold:.03, dec:.05, peak:pk, to:1400, sweep:.08 }); osc(dst, at + 20, 1500 + Math.random()*200, { a:.003, dec:.16, peak:pk*.2 }); };
  const gong = (dst, at, f, pk = .06, dec = 2.6) => { [[1, 1, 1], [1.003, .7, 1], [2.02, .3, .55], [2.98, .12, .35]].forEach(([m, k, dd]) => osc(dst, at, f*m, { a:.006, dec:dec*dd, peak:pk*k })); air(dst, at, { kind:'lowpass', f:300, dec:.08, peak:pk*.6 }); };
  const swingHum = (dst, at, f, ms, pk = .02) => osc(dst, at, f, { a:ms/1000*.5, dec:ms/1000*.5, peak:pk, to:f*1.06, glide:ms/1000*.5 });
  const slide = (dst, at, ms, pk = .02) => air(dst, at, { f:800, q:3, a:ms/1000*.4, hold:ms/1000*.3, dec:ms/1000*.3, peak:pk, to:1200, sweep:ms/1000 });
  function rimSong(dst, at, f, ms, o = {}){ const [g, t, d] = amp(dst, at, { a:ms/1000*.3, hold:ms/1000*.4, dec:ms/1000*.3, peak:o.peak ?? .03 }), m = ctx.createGain(), l = ctx.createOscillator(), lg = ctx.createGain();
    m.gain.value = .7; l.frequency.setValueAtTime(o.rate || 2, t); l.frequency.exponentialRampToValueAtTime(o.rateTo || 9, t + d*.8); lg.gain.value = .3; l.connect(lg); lg.connect(m.gain); m.connect(g);
    [[1, 1], [2.71, .22]].forEach(([r, k]) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.frequency.value = f*r; vg.gain.value = k; v.connect(vg); vg.connect(m); v.start(t); v.stop(t + d + .05); }); l.start(t); l.stop(t + d + .05); }
  /* rosette: a soft swell breathing in before it opens (its harp is the shared harp) */
  const swell = (dst, at, f, ms, pk = .02) => [1, 1.5, 2].forEach((m, n) => osc(dst, at, f*m, { a:ms/1000*.85, dec:ms/1000*.25, peak:pk*(1 - n*.3) }));
  /* tetraskele: a watermill. Water running to the wheel, the wooden pawl clacking over a tooth, the heavy clunk of a quarter, the millstone */
  const water = (dst, at, ms, pk = .02) => { air(dst, at, { kind:'lowpass', f:650, q:.6, a:ms/1000*.4, hold:ms/1000*.3, dec:ms/1000*.3, peak:pk }); for (let i = 0; i < Math.round(ms/90); i++){ const f = 420 + Math.random()*420; osc(dst, at + Math.random()*ms, f, { a:.003, dec:.05, peak:pk*.6, to:f*1.6, glide:.04 }); } };
  const pawl = (dst, at, pk = .04) => { osc(dst, at, 560, { type:'triangle', a:.002, dec:.025, peak:pk, to:440 }); osc(dst, at, 140, { a:.002, dec:.05, peak:pk*.8, to:110 }); };
  const clunk = (dst, at, pk = .5) => { osc(dst, at, 72, { dec:.3, peak:pk*.42, to:48 }); osc(dst, at, 185, { type:'triangle', dec:.12, peak:pk*.2, to:150 }); air(dst, at, { kind:'lowpass', f:420, dec:.06, peak:pk*.3 }); };
  const millstone = (dst, at, ms, pk = .03) => pulse(dst, at, { kind:'lowpass', f:160, q:.7, rate:7, rateTo:3, a:.3, hold:ms/1000*.5, dec:ms/1000*.5, peak:pk });
  /* the hurt, the held session and the pokes follow one shape for every new mascot, the same as the first four's, each in its own
     instruments: blow (its body blow), tone (one note), rattle (its small percussion), low (its deepest sound), cry (its scream) */
  const kit = k => ({
    wince: ch => { k.blow(ch, SLIP_HIT, .55); k.tone(ch, SLIP_HIT, hz(k.root, 1), .03, .6); scream(ch, SLIP_HIT + 8, { pts:k.cry.grunt, forms:k.cry.forms, dist:k.cry.dist, rasp:k.cry.rasp, peak:k.cry.peak*.5 }); },
    pain: ch => { k.blow(ch, SLIP_HIT, 1); k.tone(ch, SLIP_HIT, k.root, .045, 1.2); k.tone(ch, SLIP_HIT, hz(k.root, 1), .045, 1.2); crackle(ch, SLIP_HIT - 10, 70, 10, k.crack, .09);
      scream(ch, SLIP_HIT + 12, k.cry); k.blow(ch, SLIP_HIT + 540, .45); k.blow(ch, SLIP_HIT + 790, .32); },
    lose: ch => { k.blow(ch, SLIP_HIT, .9); k.low(ch, SLIP_HIT, k.root/2*.75); k.blow(ch, SLIP_HIT + 1440, .45); k.blow(ch, SLIP_HIT + 1690, .32); },
    held: (ch, p) => { const r = hz(k.root, stepAt(k.scale, p)); k.rattle(ch, 0, 160, .5); k.blow(ch, HELD_AT, .35); k.blow(ch, HELD_C1, .2); k.tone(ch, HELD_C1, r, .03, .7); k.tone(ch, HELD_AT, r, .045, 1.2); },
    poke: (ch, s, i) => { const r = hz(k.root, deg(k.scale, i)); ({
      up: () => { k.rattle(ch, 0, 200, .5); k.tone(ch, 200, r, .035, .8); },
      down: () => { k.tone(ch, 0, r, .032, .6); k.tone(ch, 160, hz(r, -2), .032, .8); },
      rattle: () => k.rattle(ch, 0, 420, .7),
      land: () => { k.blow(ch, 0, .18); k.blow(ch, 430, .35); k.tone(ch, 430, r, .035, .8); },
      squish: () => { k.blow(ch, 0, .4); k.tone(ch, 100, r/2, .03, .5, r); },
      wobble: () => [0, 200, 400].forEach((ms, n) => k.tone(ch, ms, hz(r, n % 2 ? 2 : 0), .028, .4)),
      pulse: () => { k.blow(ch, 0, .3); k.tone(ch, 0, r, .045, 1.2); },
      snap: () => { k.rattle(ch, 0, 60, .8); k.tone(ch, 20, hz(r, 7), .03, .5); },
      float: () => [0, 4, 7].forEach((st, n) => k.tone(ch, n*110, hz(r, st), .028, .7)) })[s](); },
  });
  const SPIRAL_KIT = { root: DS, scale: DOR, crack: 2200, blow: stone, tone: (ch, at, f, pk, dur, to) => requinta(ch, at, f, { hold:dur*.4, dec:dur*.6, peak:pk, to }),
    rattle: (ch, at, ms, k) => cunchas(ch, at, ms, .045*k, 24), low: (ch, at, f) => requinta(ch, at, f, { a:.08, hold:.5, dec:1.4, peak:.05, to:f*.8 }),
    /* its scream: an airy, breath-torn keen */
    cry: { pts:[[0, 480], [.12, 880], [.6, 650], [1.3, 260]], grunt:[[0, 420], [.07, 520], [.35, 330]], forms:[[800,1],[2300,.6],[3000,.3]], formsTo:[[600,1],[1700,.5],[2600,.2]], dist:2, rasp:.5, wob:7, peak:.08 } };
  const OAK_KIT = { root: DO, scale: PENT, crack: 1100, blow: pandeiro, tone: (ch, at, f, pk, dur, to) => ocarina(ch, at, f, { hold:dur*.4, dec:dur*.6, peak:pk*1.1, to }),
    rattle: (ch, at, ms, k) => rustle(ch, at, ms, .035*k), low: (ch, at, f) => { creak(ch, at, 1400, 70, 45, .035); ocarina(ch, at, f, { a:.1, hold:.4, dec:1.4, peak:.05, to:f*.8 }); },
    /* its scream: a groaning cry with the creak of splitting wood under it */
    cry: { pts:[[0, 240], [.14, 470], [.6, 360], [1.4, 110]], grunt:[[0, 190], [.07, 250], [.4, 130]], forms:[[650,1],[1100,.6],[2400,.25]], formsTo:[[420,1],[800,.5],[2200,.2]], dist:3.5, rasp:.45, wob:5, peak:.13 } };
  /* Mogor labyrinth: Bronze Age stone. A lithophone (tuned struck stones), a low, hollow horn, pebbles and footsteps on earth. Scale: D aeolian */
  const AEO = [0,2,3,5,7,8,10,12,14,15,17,19,20,22,24], DM = 293.66;
  const litho = (dst, at, f, pk = .06, dec = 1.1) => { osc(dst, at, f, { a:.002, dec, peak:pk*1.6 }); osc(dst, at, f*2.76, { a:.002, dec:dec*.3, peak:pk*.5 }); osc(dst, at, f*5.4, { a:.001, dec:.05, peak:pk*.2 }); air(dst, at, { f:Math.min(f*3, 2000), q:3, dec:.02, peak:pk*.6 }); };
  function horn(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.1, hold:.4, dec:.5 }, o, { peak:(o.peak ?? .05)*1.6 })), lp = ctx.createBiquadFilter(), sh = shaper(lp, 1.5);
    lp.type = 'lowpass'; lp.Q.value = .7; lp.frequency.setValueAtTime(500, t); lp.frequency.linearRampToValueAtTime(1000, t + Math.min(.3, d)); lp.connect(g);
    const v = ctx.createOscillator(); v.type = 'sawtooth'; v.frequency.setValueAtTime(f*.9, t); v.frequency.exponentialRampToValueAtTime(f, t + .12); if (o.to) v.frequency.exponentialRampToValueAtTime(o.to, t + d); lfo(t + .15, d, 5, f*.006, v.frequency); v.connect(sh); v.start(t); v.stop(t + d + .05); }
  const steps = (dst, at, pk = .5) => { osc(dst, at, 75, { dec:.13, peak:pk*.32, to:45 }); air(dst, at, { kind:'lowpass', f:320, dec:.07, peak:pk*.28 }); };
  const pebbles = (dst, at, ms, pk = .04) => { const n = Math.max(2, Math.round(ms/35)); for (let i = 0; i < n; i++) air(dst, at + i*ms/n + Math.random()*20, { f:1100 + Math.random()*700, q:4, dec:.015, peak:pk*(.5 + Math.random()*.5) }); };
  /* Ourense torc: castro gold and bronze. A bronze chime (harmonic, warm), small gold rings jangling (kept soft), a dull metal clank for its
     blows, a bronze hum. Scale: D lydian */
  const LYD = [0,2,4,6,7,9,11,12,14,16,18,19,21,23,24], DT = 293.66;
  const chime = (dst, at, f, pk = .05, dec = 1.6) => [[1, 1, 1], [2, .35, .6], [3, .14, .4], [4.2, .06, .25]].forEach(([m, k, dd]) => osc(dst, at, f*m, { a:.003, dec:dec*dd, peak:pk*k*1.5 }));
  const jangle = (dst, at, ms, pk = .03) => { const n = Math.max(2, Math.round(ms/45)); for (let i = 0; i < n; i++){ const k = pk*(i % 2 ? .7 : 1); osc(dst, at + i*ms/n, 1900, { a:.001, dec:.22, peak:k }); osc(dst, at + i*ms/n, 2650, { a:.001, dec:.16, peak:k*.5 }); } };
  const clank = (dst, at, pk = .5) => { fm(dst, at, 170, { ratio:1.41, index:4, dec:.3, peak:pk*.14 }); osc(dst, at, 70, { dec:.18, peak:pk*.3, to:50 }); };
  /* hexapetal rosette: the pastoral sun, kept warm and quiet (the user found its shepherd's whistle and snare rolls grating). A soft, round
     low flute-like tone with no vibrato, a deep frame drum played with the hand, and a big soft drum under its blows. Scale: D major */
  const ION = [0,2,4,5,7,9,11,12,14,16,17,19,21,23,24], DR = 293.66;
  function sol(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.05, hold:.25, dec:.4 }, o, { peak:(o.peak ?? .05)*1.1 })), lp = ctx.createBiquadFilter();
    lp.type = 'lowpass'; lp.frequency.value = Math.min(f*2, 900); lp.Q.value = .3; lp.connect(g);
    [[.5, 1], [1, .18]].forEach(([m, k]) => { const v = ctx.createOscillator(), vg = ctx.createGain(); v.frequency.setValueAtTime((o.from || f)*m, t); if (o.from) v.frequency.exponentialRampToValueAtTime(f*m, t + .1); if (o.to) v.frequency.exponentialRampToValueAtTime(o.to*m, t + d);
      vg.gain.value = k; v.connect(vg); vg.connect(lp); v.start(t); v.stop(t + d + .05); }); }
  const tamboril = (dst, at, pk = .5) => { osc(dst, at, 150, { dec:.12, peak:pk*.28, to:105 }); air(dst, at, { f:500, q:.7, dec:.05, peak:pk*.04 }); };
  const roll = (dst, at, ms, pk = .5) => { const n = Math.max(2, Math.round(ms/160)); for (let i = 0; i < n; i++) tamboril(dst, at + i*ms/n, pk*(.4 + .6*i/n)); };
  const sunDrum = (dst, at, pk = .5) => { osc(dst, at, 95, { dec:.4, peak:pk*.35, to:55 }); tamboril(dst, at, pk*.4); };
  /* tetraskele: the Galician dance band's clarinet and acordeón (both listed among Galician wind instruments), and the texoletas (slate
     clappers, drier and higher than the triskele's wooden tarrañolas). Scale: D harmonic minor */
  const HMIN = [0,2,3,5,7,8,11,12,14,15,17,19,20,23,24], DV = 293.66;
  function clarinete(dst, at, f, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.06, hold:.3, dec:.35 }, o, { peak:(o.peak ?? .05)*1.1 })), lp = ctx.createBiquadFilter(), body = ctx.createBiquadFilter();
    lp.type = 'lowpass'; lp.frequency.value = 1250; body.type = 'peaking'; body.frequency.value = 620; body.gain.value = 4; body.Q.value = 1.2; body.connect(lp); lp.connect(g);
    const v = ctx.createOscillator(); v.type = 'square'; v.frequency.setValueAtTime(o.from || f, t); if (o.from) v.frequency.exponentialRampToValueAtTime(f, t + .1); if (o.to) v.frequency.exponentialRampToValueAtTime(o.to, t + d);
    lfo(t + .2, d, 5, f*.004, v.frequency); v.connect(body); v.start(t); v.stop(t + d + .05); breath(lp, t, d, Math.min(f*3, 1900), .015); }
  function acordeon(dst, at, root, semis, o = {}){ const [g, t, d] = amp(dst, at, Object.assign({ a:.05, hold:.5, dec:.4 }, o, { peak:(o.peak ?? .04)*.8 })), lp = ctx.createBiquadFilter();
    lp.type = 'lowpass'; lp.frequency.value = 1400; lp.Q.value = .5; lp.connect(g);
    semis.forEach(sm => [-4, 4].forEach(c => { const v = ctx.createOscillator(); v.type = 'square'; v.frequency.value = hz(root, sm); v.detune.value = c; const vg = ctx.createGain(); vg.gain.value = .5/semis.length; v.connect(vg); vg.connect(lp); v.start(t); v.stop(t + d + .05); })); }
  const texoletas = (dst, at, ms, pk = .04) => { const n = Math.max(2, Math.round(ms/70)); for (let i = 0; i < n; i++){ const t0 = at + i*ms/n; osc(dst, t0, 1300, { type:'triangle', dec:.02, peak:pk, to:1100 }); air(dst, t0, { f:2300, q:4, dec:.015, peak:pk*.8 }); } };
  const knock = (dst, at, pk = .5) => { osc(dst, at, 90, { dec:.16, peak:pk*.35, to:60 }); osc(dst, at, 400, { type:'triangle', dec:.04, peak:pk*.12, to:300 }); };
  const MAZE_KIT = { root: DM, scale: AEO, crack: 1500, blow: steps, tone: (ch, at, f, pk, dur, to) => to ? horn(ch, at, f/2, { hold:dur*.4, dec:dur*.6, peak:pk*.8, to:to/2 }) : litho(ch, at, f, pk, dur), rattle: (ch, at, ms, k) => pebbles(ch, at, ms, .05*k),
    low: (ch, at, f) => horn(ch, at, f/2, { a:.15, hold:.6, dec:1.4, peak:.06, to:f*.4 }),
    /* its scream: a hollow cry, as if out of the rock */
    cry: { pts:[[0, 300], [.13, 600], [.6, 450], [1.4, 150]], grunt:[[0, 250], [.07, 330], [.38, 180]], forms:[[700,1],[1150,.6],[2500,.25]], formsTo:[[460,1],[850,.5],[2300,.2]], dist:2.5, rasp:.3, wob:6, peak:.1 } };
  const TORC_KIT = { root: DT, scale: LYD, crack: 2000, blow: clank, tone: (ch, at, f, pk, dur, to) => chime(ch, at, to ? (f + to)/2 : f, pk, dur*1.2), rattle: (ch, at, ms, k) => jangle(ch, at, ms, .03*k),
    low: (ch, at, f) => { chime(ch, at, f, .06, 3); osc(ch, at, f/2, { a:.05, hold:.4, dec:1.6, peak:.05 }); },
    /* its scream: a high, metallic keen */
    cry: { pts:[[0, 520], [.12, 960], [.55, 700], [1.3, 280]], grunt:[[0, 450], [.06, 560], [.33, 340]], forms:[[900,1],[2600,.6],[3600,.3]], formsTo:[[650,1],[1900,.5],[3000,.2]], dist:2, rasp:.3, wob:8, peak:.045 } };
  const ROSE_KIT = { root: DR, scale: ION, crack: 1800, blow: sunDrum, tone: (ch, at, f, pk, dur, to) => sol(ch, at, f, { hold:dur*.4, dec:dur*.6, peak:pk, to }), rattle: (ch, at, ms, k) => roll(ch, at, ms, .35*k),
    low: (ch, at, f) => { sunDrum(ch, at, .8); sol(ch, at, f, { a:.08, hold:.5, dec:1.3, peak:.05, to:f*.8 }); },
    /* its scream: a bright cry */
    cry: { pts:[[0, 400], [.12, 760], [.6, 560], [1.3, 220]], grunt:[[0, 360], [.07, 450], [.36, 280]], forms:[[850,1],[2100,.6],[3000,.3]], formsTo:[[620,1],[1600,.5],[2600,.2]], dist:2.2, rasp:.35, wob:7, peak:.06 } };
  const TETRA_KIT = { root: DV, scale: HMIN, crack: 1600, blow: knock, tone: (ch, at, f, pk, dur, to) => clarinete(ch, at, f, { hold:dur*.4, dec:dur*.6, peak:pk, to }), rattle: (ch, at, ms, k) => texoletas(ch, at, ms, .04*k),
    low: (ch, at, f) => acordeon(ch, at, f, [0, 3, 7], { a:.1, hold:.8, dec:1.2, peak:.06 }),
    /* its scream: a raw, reedy cry */
    cry: { pts:[[0, 360], [.12, 720], [.6, 520], [1.4, 180]], grunt:[[0, 320], [.07, 410], [.38, 230]], forms:[[750,1],[1250,.6],[2700,.3]], formsTo:[[500,1],[900,.5],[2400,.2]], dist:3, rasp:.35, wob:7, peak:.055 } };
  /* double helix: life itself. Glass tones (rubbed glass, round and clean), a heartbeat for its blows, a thread twisted tight, and the pairs
     latching. Its scale is spelled with the four letters DNA is written in: A, C, G and T, sung as ti (B) */
  const ACGT = [0,2,3,10,12,14,15,22,24,26,27], DD = 220;
  const glass = (dst, at, f, pk = .05, dec = 1.4, to) => { osc(dst, at, f, { a:.018, dec, peak:pk*1.5, to }); osc(dst, at, f*1.004, { a:.03, dec:dec*.8, peak:pk*.5, to }); osc(dst, at, f*2.32, { a:.004, dec:dec*.22, peak:pk*.2 }); };
  const latch = (dst, at, f, pk = .03) => { osc(dst, at, f, { type:'triangle', a:.002, dec:.05, peak:pk, to:f*1.3, glide:.03 }); osc(dst, at + 14, f/2, { a:.002, dec:.07, peak:pk*.9 }); air(dst, at, { kind:'lowpass', f:1200, a:.001, dec:.014, peak:pk*.5 }); };
  const pulseBeat = (dst, at, pk = .5) => { osc(dst, at, 88, { a:.006, dec:.2, peak:pk*.42, to:46 }); osc(dst, at, 168, { type:'triangle', a:.004, dec:.08, peak:pk*.12, to:110 }); air(dst, at, { kind:'lowpass', f:260, dec:.06, peak:pk*.18 }); };
  const heartbeat = (dst, at, pk = .5) => { pulseBeat(dst, at, pk); pulseBeat(dst, at + 170, pk*.62); };
  /* a thread wound tight: fibres catching as it turns, and its note climbing with the strain */
  const thread = (dst, at, ms, f, to, pk = .02) => { osc(dst, at, f, { type:'triangle', a:ms/1000*.7, dec:ms/1000*.3, peak:pk, to, glide:ms/1000 }); pulse(dst, at, { f:620, q:4, rate:16, rateTo:44, shape:'triangle', a:ms/1000*.6, dec:ms/1000*.4, peak:pk*1.3 }); };
  const zip = (dst, at, ms, n, up = true, pk = .025) => { for (let i = 0; i < n; i++) latch(dst, at + ms*(1 - Math.pow(1 - i/n, 1.5)), hz(DD*2, ACGT[up ? i % 7 : 6 - i % 7]), pk*(.7 + .3*i/n)); };
  const DNA_KIT = { root: DD, scale: ACGT, crack: 1700, blow: pulseBeat, tone: (ch, at, f, pk, dur, to) => glass(ch, at, f, pk, dur*1.2, to), rattle: (ch, at, ms, k) => zip(ch, at, ms, Math.max(3, Math.round(ms/50)), true, .04*k),
    low: (ch, at, f) => { heartbeat(ch, at, .8); glass(ch, at, f, .06, 2.4, f*.8); },
    /* its scream: a clear voice that frays */
    cry: { pts:[[0, 420], [.12, 820], [.6, 590], [1.4, 200]], grunt:[[0, 370], [.07, 470], [.37, 270]], forms:[[820,1],[1500,.6],[2800,.3]], formsTo:[[560,1],[1050,.5],[2500,.2]], dist:2.4, rasp:.3, wob:8, peak:.065 } };
  /* the wheel's timing, shared by the six new voices (every figure turns on the same keyframes): ticks speeding up through the drawing,
     a quick run through the wind-up, and four beats building to the impact, louder each time */
  const TICKS = [0, .3, .52, .7, .84, .94].map(x => Math.round(x*DRAW)), WINDS = [0, 55, 100, 138, 168].map(ms => DRAW + ms), BUILD = [HIT - 330, HIT - 200, HIT - 110, HIT - 50];
  const V = {
    wheel: {
      turn: (ch, p) => { ratchet(ch, [0,.3,.52,.7,.84,.94].map(x => x*DRAW), 1500, .07); ratchet(ch, [0,55,100,138,168].map(ms => DRAW + ms), 1900, .1); sho(ch, 0, hz(D3, stepAt(IN, p)), { a:.7, hold:.15, dec:.3, peak:.012 }); [HIT-330, HIT-200, HIT-110, HIT-50].forEach((ms, i) => drum(ch, ms, 110, .08 + i*.035, .15)); },
      hit: (ch, p) => { fm(ch, -50, 2100, { ratio:3.1, index:2, dec:.05, peak:.14 }); drum(ch, 0, 48, .45, .8); bell(ch, 10, hz(D3, stepAt(IN, p)), { dec:2.8, peak:.12 }); bell(ch, 10, hz(D3*2, stepAt(IN, p)), { dec:1.8, peak:.05 }); fm(ch, 0, 520, { ratio:1.41, index:5, dec:.6, peak:.06 }); },
      /* poke sounds: nine small styles (up, down, rattle, land, squish, wobble, pulse, snap, float), quiet and never strident, on a random note
         of the scale; each mascot's reactions (POKE) pick one. The hop's landing is at about 430 ms */
      poke: (ch, k, i) => { const r = hz(D3*2, deg(IN, i)); ({
        up: () => { ratchet(ch, [0, 40, 90, 150, 230], 1700, .045); bell(ch, 240, r, { dec:1, peak:.035 }); },
        down: () => { ratchet(ch, [0, 60, 140, 250], 1300, .045); bell(ch, 260, r/2, { dec:1.2, peak:.035 }); },
        rattle: () => ratchet(ch, [0, 55, 110, 165, 220, 275, 330, 385], 1500, .05),
        land: () => { drum(ch, 0, 90, .16, .2); drum(ch, 430, 60, .3, .35); bell(ch, 430, r, { dec:.9, peak:.035 }); },
        squish: () => { drum(ch, 0, 55, .3, .4); osc(ch, 110, r/2, { type:'triangle', a:.01, dec:.35, peak:.05, to:r }); },
        wobble: () => { ratchet(ch, [0, 90, 200, 310], 1400, .04); bell(ch, 0, r/2, { dec:.6, peak:.03 }); },
        pulse: () => { drum(ch, 0, 70, .2, .3); bell(ch, 0, r, { dec:1.4, peak:.05 }); },
        snap: () => { fm(ch, 0, 2100, { ratio:3.1, index:2, dec:.05, peak:.06 }); bell(ch, 30, r, { dec:.7, peak:.03 }); },
        float: () => { sho(ch, 0, r/2, { a:.3, hold:.3, dec:.5, peak:.01 }); bell(ch, 300, r, { dec:1.2, peak:.025 }); } })[k](); },
      /* held: two pushes, each checked: soft clicks gather, a light drum and the session bell on the first check, then the full bell on the second, the same note both times: no rise, no fall */
      held: (ch, p) => { const r = hz(D3, stepAt(IN, p)); ratchet(ch, [0, 120, HELD_C1 + 160, HELD_C1 + 270], 1500, .045); drum(ch, HELD_AT, 62, .32, .4); drum(ch, HELD_C1, 70, .18, .3); bell(ch, HELD_C1, r, { dec:.8, peak:.04 }); bell(ch, HELD_AT, r, { dec:1.5, peak:.06 }); },
      slip: (ch, p) => { ratchet(ch, [0,140,300,480,690], 1200, .06); bell(ch, 200, hz(D3/2, stepAt(IN, p)), { dec:1.4, peak:.04 }); },
      /* a lost session is only a wince: a light knock, one short clash, a cut-off grunt. The death scream is kept for a lost level */
      wince: ch => { drum(ch, SLIP_HIT, 48, .55, .4); bell(ch, SLIP_HIT, hz(D3, 1), { dec:.8, peak:.035 }); scream(ch, SLIP_HIT + 5, { pts:[[0, 200], [.07, 265], [.38, 150]], forms:[[600,1],[1000,.5],[2400,.2]], dist:3, rasp:.25, peak:.045 }); },
      /* pain, when a whole level is lost, on the slip's impact (SLIP_HIT): a body blow, the bells clashing a semitone apart, an iron crack, and a death scream, then a heartbeat on the temple
         drum in time with the bruise's two pulses. Every mascot's pain follows this shape, its scream voiced its own way */
      pain: ch => { drum(ch, SLIP_HIT, 40, 1, .9); bell(ch, SLIP_HIT, D3, { dec:1.6, peak:.05 }); bell(ch, SLIP_HIT, hz(D3, 1), { dec:1.6, peak:.05 }); fm(ch, SLIP_HIT - 15, 2400, { ratio:1.41, index:10, dec:.16, peak:.08 }); crackle(ch, SLIP_HIT - 10, 60, 10, 2600, .1);
        scream(ch, SLIP_HIT + 10, { pts:[[0, 260], [.13, 540], [.55, 420], [1.35, 140]], forms:[[800,1],[1150,.7],[2800,.35]], formsTo:[[480,1],[820,.6],[2500,.2]], dist:3, rasp:.2, peak:.09 }); drum(ch, SLIP_HIT + 540, 52, .5, .3); drum(ch, SLIP_HIT + 790, 52, .34, .3); },
      /* a whole level lost: one heavy, falling blow, and the heart beats a second time with the bruise's second pulse */
      lose: ch => { drum(ch, SLIP_HIT, 36, .9, 1.5); bell(ch, SLIP_HIT, D3/2*.75, { dec:4, peak:.11 }); drum(ch, SLIP_HIT + 1440, 52, .5, .3); drum(ch, SLIP_HIT + 1690, 52, .34, .3); },
      adapt: ch => { drum(ch, 0, 40, .6, 1.2); bell(ch, 0, D3/2, { dec:5, peak:.16 }); bell(ch, 0, D3, { dec:3, peak:.06 }); ratchet(ch, passes(45, ADAPT_MS), 1500, .08); passes(90, ADAPT_MS).forEach((ms, i) => drum(ch, ms, 80, .25 + Math.min(i, 12)*.03, .25)); sho(ch, 300, D3, { a:1.6, hold:.6, dec:1, peak:.02 });
        drum(ch, STAMP_AT, 38, 1, 1.6); bell(ch, STAMP_AT, D3/2*1.335, { dec:6, peak:.14 }); fm(ch, STAMP_AT, 1800, { ratio:1.41, index:9, dec:1.4, idec:.6, peak:.04 }); },
      drain: ch => { [0,400,750,1050,1300,1500,1660,1790,1900].forEach((ms, i) => drum(ch, ms, 70 + i*6, .2 + i*.05, .3)); IN.slice(0, 7).forEach((i, n) => bell(ch, 200 + n*250, hz(D3*2, i), { dec:1.6, peak:.03 })); sho(ch, 600, D3*2, { a:1.3, hold:0, dec:.3, peak:.02 }); },
      reveal: (ch, lv) => { const r = hz(D3, deg(IN, (lv - 1) % 5)); [0,280,560].forEach((ms, i) => drum(ch, ms, i === 2 ? 40 : 60, i === 2 ? 1 : .6, i === 2 ? 1.4 : .5)); bell(ch, 560, r/2, { dec:5, peak:.13 }); sho(ch, 560, r, { a:.25, hold:1.2, dec:1.2, peak:.024 }); },
      burst: (ch, lv, ts) => { const r = hz(D3, deg(IN, (lv - 1) % 5)); drum(ch, 0, 42, 1, 1.4); bell(ch, 0, r, { dec:4, peak:.1 }); ts.forEach((ms, i) => bell(ch, 80 + ms, Math.min(hz(r*4, deg(IN, i % 11)), 4000), { dec:.8, peak:.02 })); },
    },
    tri: {
      /* built like the wheel: clappers that click with the coiling spiral, jingles on the whip, then one ringing harp strum and the bombo on the impact.
         The Galician gaita is kept for the one big moment, when "Adapted" lands. Each session the harp climbs one step of the scale */
      turn: (ch, p) => { tarranolas(ch, [0,.3,.52,.7,.84,.94].map(x => x*DRAW), .055); [DRAW, DRAW + 80, DRAW + 145, DRAW + 195, HIT - 40].forEach((ms, i) => pandeireta(ch, ms, .02 + i*.008)); },
      hit: (ch, p) => { const r = hz(GAITA, stepAt(MIX, p)); bombo(ch, 0, .8); strum(ch, 0, r, [0, 7, 12], 22, .065); pandeireta(ch, 0, .05); },
      poke: (ch, k, i) => { const r = hz(GAITA, deg(MIX, i)); ({
        up: () => { tarranolas(ch, [0, 50, 110, 180], .035); harp(ch, 200, r, .04, 1); },
        down: () => { tarranolas(ch, [0, 70, 160], .035); harp(ch, 200, r/2, .04, 1.2); },
        rattle: () => tarranolas(ch, [0, 55, 110, 165, 220, 275, 330, 385], .045),
        land: () => { bombo(ch, 0, .25); bombo(ch, 430, .4); harp(ch, 430, r, .04, 1); },
        squish: () => { bombo(ch, 0, .45); strum(ch, 120, r/2, [0, 7, 12], 30, .035, 1); },
        wobble: () => { tarranolas(ch, [0, 90, 200, 310], .035); harp(ch, 0, r/2, .03, .6); },
        pulse: () => { bombo(ch, 0, .35); harp(ch, 0, r, .045, 1.4); harp(ch, 0, hz(r, 7), .025, 1.2); },
        snap: () => { pandeireta(ch, 0, .02); harp(ch, 20, hz(r, 12), .03, .6); },
        float: () => strum(ch, 0, r, [0, 4, 7, 12], 90, .03, 1.6) })[k](); },
      held: (ch, p) => { const r = hz(GAITA, stepAt(MIX, p)); tarranolas(ch, [0, 120, HELD_C1 + 160, HELD_C1 + 270], .04); bombo(ch, HELD_AT, .45); bombo(ch, HELD_C1, .25); harp(ch, HELD_C1, r, .035, .9); harp(ch, HELD_AT, r, .05, 1.6); },
      slip: (ch, p) => { const r = hz(GAITA, stepAt(MIX, p)); tarranolas(ch, [0, 160, 350, 580, 850], .045); harp(ch, 200, r/2, .05, .9); harp(ch, 600, hz(r/2, -2), .04, 1.1); },
      wince: ch => { bombo(ch, SLIP_HIT, .65); harp(ch, SLIP_HIT, hz(GAITA, 1), .05, .4); scream(ch, SLIP_HIT + 10, { pts:[[0, 380], [.08, 470], [.42, 300]], forms:[[420,1],[2200,.5],[2900,.25]], dist:1.6, rasp:.2, peak:.04 }); },
      /* pain: harp strings snapping, and a keening scream (the Celtic and Galician wail for the dead), high and falling; a heartbeat on the bombo */
      pain: ch => { bombo(ch, SLIP_HIT, 1.1); harp(ch, SLIP_HIT, GAITA, .06, .6); harp(ch, SLIP_HIT, hz(GAITA, 1), .06, .6); osc(ch, SLIP_HIT, 2600, { type:'sawtooth', dec:.2, peak:.04, to:180 }); air(ch, SLIP_HIT, { f:3200, q:2, dec:.04, peak:.12 });
        scream(ch, SLIP_HIT + 20, { pts:[[0, 430], [.15, 800], [.7, 610], [1.6, 250]], forms:[[380,1],[2300,.6],[3000,.3]], formsTo:[[780,1],[1150,.5],[2700,.25]], dist:1.6, rasp:.18, wob:6, peak:.08 }); bombo(ch, SLIP_HIT + 540, .55); bombo(ch, SLIP_HIT + 790, .38); },
      /* a whole level lost: one heavy, falling blow, and the gaita's drone dying */
      lose: ch => { bombo(ch, SLIP_HIT, 1); harp(ch, SLIP_HIT, GAITA/4*1.5, .06, 1.6); ronco(ch, SLIP_HIT, GAITA/4, { a:.05, hold:.3, dec:.35, peak:.04, dying:true }); bombo(ch, SLIP_HIT + 1440, .55); bombo(ch, SLIP_HIT + 1690, .38); },
      adapt: ch => { bombo(ch, 0, .9); harp(ch, 0, GAITA/2, .07, 3); tarranolas(ch, passes(45, ADAPT_MS, TRI_SPIN), .05); passes(120, ADAPT_MS, TRI_SPIN).forEach(ms => pandeireta(ch, ms, .03));
        MIX.slice(0, 10).forEach((sm, n) => harp(ch, 250 + n*140, hz(GAITA, sm), .035, 1.4));
        ronco(ch, STAMP_AT - 500, GAITA/4, { a:.45, hold:1, dec:.7, peak:.05 }); gaita(ch, STAMP_AT, [[0, 0], [260, 7, 'g']], { len:1.1, peak:.05 });
        bombo(ch, STAMP_AT, 1); strum(ch, STAMP_AT, GAITA/2, [0, 7, 12, 16, 19], 18, .06, 3); },
      drain: ch => { tarranolas(ch, [0,400,750,1050,1300,1500,1660,1790,1900], .05); MIX.slice(0, 7).forEach((sm, n) => harp(ch, 200 + n*250, hz(GAITA*2, sm), .025, 1.2)); swirl(ch, 500, { f:200, to:2000, q:3, a:1.3, dec:.15, peak:.03, rate:2, rateTo:12 }); },
      reveal: (ch, lv) => { const r = hz(GAITA, MIX[(lv - 1) % 5]); [0, 280, 560].forEach((ms, i) => bombo(ch, ms, i === 2 ? 1 : .55)); pandeireta(ch, 560, .05); strum(ch, 560, r/2, [0, 7, 12, 16], 22, .065, 3); },
      burst: (ch, lv, ts) => { const r = hz(GAITA, MIX[(lv - 1) % 5]); bombo(ch, 0, 1); harp(ch, 0, r/2, .07, 3); ts.forEach((ms, i) => harp(ch, 80 + ms, Math.min(hz(r*2, MIX[i % MIX.length] + 12*Math.floor(i / MIX.length)), 3500), .025, .9)); },
    },
    stag: {
      turn: (ch, p) => { [0, DRAW*.5, DRAW*.8, DRAW, DRAW + 160, DRAW + 260].forEach((ms, i) => drum(ch, ms, 52 + (i % 2)*14, .18 + i*.05, .35)); air(ch, DRAW, { f:500, to:1500, q:2, a:.3, dec:.06, peak:.06 }); },
      hit: (ch, p) => { const r = hz(D3/2, stepAt(MINP, p)); drum(ch, 0, 42, .9, .9); carnyx(ch, 30, r, { hold:.35, dec:.5, peak:.075 }); [233,371].forEach((f, i) => osc(ch, i*8, f, { type:'triangle', dec:.12, peak:.15, to:f*.85 })); crackle(ch, 80, 250, 8, 900, .08); },
      poke: (ch, k, i) => { const r = hz(D3/2, deg(MINP, i)); ({
        up: () => { drum(ch, 0, 60, .2, .3); drum(ch, 150, 52, .25, .3); air(ch, 60, { f:600, to:300, q:1.5, a:.02, dec:.25, peak:.05 }); },
        down: () => { drum(ch, 0, 48, .35, .5); air(ch, 0, { f:300, to:150, q:1.2, a:.05, dec:.4, peak:.05 }); },
        rattle: () => { crackle(ch, 0, 320, 10, 900, .05); drum(ch, 0, 58, .2, .3); },
        land: () => { drum(ch, 0, 70, .2, .25); drum(ch, 430, 46, .45, .5); crackle(ch, 430, 40, 4, 900, .05); },
        squish: () => { drum(ch, 0, 44, .4, .5); carnyx(ch, 60, r, { hold:.1, dec:.35, peak:.03 }); },
        wobble: () => [0, 200, 400].forEach((ms, n) => drum(ch, ms, 56, .22 - n*.04, .3)),
        pulse: () => { drum(ch, 0, 40, .3, .5); carnyx(ch, 0, r, { hold:.25, dec:.4, peak:.035 }); },
        snap: () => [0, 130].forEach(ms => osc(ch, ms, 233, { type:'triangle', dec:.08, peak:.15, to:200 })),
        float: () => { drum(ch, 0, 62, .12, .3); air(ch, 0, { f:500, to:900, q:1.5, a:.1, dec:.3, peak:.035 }); } })[k](); },
      held: (ch, p) => { const r = hz(D3/2, stepAt(MINP, p)); drum(ch, HELD_C1, 54, .26, .35); drum(ch, HELD_AT, 48, .42, .5); carnyx(ch, HELD_AT, r, { hold:.15, dec:.35, peak:.03 }); },
      slip: (ch, p) => { const r = hz(D3/2, stepAt(MINP, p)); carnyx(ch, 0, r, { hold:.2, dec:.7, peak:.04 }); drum(ch, 700, 45, .35, .6); },
      wince: ch => { drum(ch, SLIP_HIT, 46, .6, .45); crackle(ch, SLIP_HIT, 40, 5, 1100, .08); scream(ch, SLIP_HIT + 5, { pts:[[0, 175], [.07, 240], [.4, 110]], forms:[[650,1],[1200,.5],[2500,.25]], dist:4, rasp:.4, peak:.055 }); },
      /* pain: bone cracking and a stag's death scream (real deer scream), harsh and raw, sinking into a bellow; a heartbeat on the war drum */
      pain: ch => { drum(ch, SLIP_HIT, 40, 1, .9); crackle(ch, SLIP_HIT, 120, 14, 1100, .14); scream(ch, SLIP_HIT + 5, { pts:[[0, 330], [.12, 690], [.6, 500], [1.45, 115]], forms:[[700,1],[1300,.6],[2600,.3]], formsTo:[[430,1],[900,.5],[2300,.2]], dist:4.5, rasp:.4, wob:8, peak:.11 });
        roar(ch, SLIP_HIT + 200, 160, 60, { hold:.4, dec:.6, peak:.07 }); drum(ch, SLIP_HIT + 540, 55, .5, .3); drum(ch, SLIP_HIT + 790, 55, .34, .3); },
      lose: ch => { drum(ch, SLIP_HIT, 34, 1, 1.6); carnyx(ch, SLIP_HIT, D3/4*1.5, { hold:.5, dec:1.1, peak:.07 }); drum(ch, SLIP_HIT + 1440, 55, .5, .3); drum(ch, SLIP_HIT + 1690, 55, .34, .3); },
      adapt: ch => { drum(ch, 0, 38, 1, 1.4); roar(ch, 150, 85, 150, { hold:1.1 }); [[0,0],[350,7],[650,12]].forEach(([ms, i]) => carnyx(ch, STAMP_AT - 650 + ms, hz(D3/2, i), { hold:ms === 650 ? .8 : .25, dec:.6, peak:.08 }));
        [280,490,700,800,910,1120,1330,1440,1540,1750,1850,1925].forEach((ms, i) => drum(ch, ms, i % 3 === 2 ? 40 : 55, .3 + Math.min(i, 8)*.05, .4)); drum(ch, STAMP_AT, 34, 1, 1.6); crackle(ch, 300, 2400, 30, 800, .07); },
      drain: ch => { pulse(ch, 0, { f:500, q:6, rate:28, shape:'square', a:.02, dec:.5, peak:.08 }); air(ch, 520, { kind:'highpass', f:2400, dec:.06, peak:.4 }); drum(ch, 520, 60, .5, .5); osc(ch, 520, 1900, { dec:.025, peak:.06 });
        [[880,.2],[1050,.12],[1120,.16],[1260,.1],[1330,.06]].forEach(([ms, pk], i) => { osc(ch, ms, 210 - i*14, { type:'triangle', dec:.1, peak:pk, to:150 }); air(ch, ms, { f:1100, q:4, dec:.04, peak:pk }); }); [0,600,1050,1400,1650,1830,1950].forEach((ms, i) => drum(ch, ms, 45, .15 + i*.05, .3)); },
      reveal: (ch, lv) => { const r = hz(D3/2, deg(MINP, (lv - 1) % 5)); [0,200,400].forEach((ms, i) => drum(ch, ms, 40, .5 + i*.2, .8)); [[0,0],[220,7],[440,12]].forEach(([ms, i]) => carnyx(ch, ms, hz(r, i), { hold:ms === 440 ? 1 : .15, dec:ms === 440 ? .9 : .2, peak:.08 })); },
      burst: (ch, lv, ts) => { const r = hz(D3/2, deg(MINP, (lv - 1) % 5)); drum(ch, 0, 36, 1, 1.4); carnyx(ch, 0, r*2, { hold:.7, dec:.9, peak:.08 }); ts.forEach((ms, i) => air(ch, 80 + ms, { f:800 + (i % 6)*170, q:9, dec:.07, peak:.14 })); },
    },
    snake: {
      turn: (ch, p) => { const r = hz(D3, stepAt(PHRY, p)); sistrum(ch, 0, 10, TURN*.07, .035); gurdy(ch, 0, D3/2, { a:.3, hold:.8, dec:.5, peak:.035, buzz:9 }); [0,1,3,5].forEach((i, n) => lyre(ch, 300 + n*110, hz(r, i), .045)); air(ch, 100, { kind:'highpass', f:2500, to:7000, a:.8, dec:.06, peak:.05 }); },
      hit: (ch, p) => { const r = hz(D3, stepAt(PHRY, p)); frame(ch, 0, .5); air(ch, 0, { kind:'highpass', f:2600, dec:.03, peak:.3 }); gurdy(ch, 0, r, { a:.02, hold:.5, dec:.4, peak:.055, buzz:13 }); [0,7,12].forEach((i, n) => lyre(ch, n*20, hz(r, i), .05)); sistrum(ch, 30, 3, 40, .04); },
      poke: (ch, k, i) => { const r = hz(D3, deg(PHRY, i)); ({
        up: () => { sistrum(ch, 0, 5, 35, .02); lyre(ch, 150, r, .04); },
        down: () => { lyre(ch, 0, r, .035); lyre(ch, 150, hz(r, -1), .035); },
        rattle: () => sistrum(ch, 0, 9, 40, .03),
        land: () => { frame(ch, 0, .2); frame(ch, 430, .35); lyre(ch, 430, r, .04); },
        squish: () => { frame(ch, 0, .4); gurdy(ch, 80, r, { a:.02, hold:.15, dec:.3, peak:.03, buzz:10 }); },
        wobble: () => { air(ch, 0, { kind:'highpass', f:3000, a:.03, dec:.35, peak:.04 }); lyre(ch, 60, r, .03); lyre(ch, 180, hz(r, 1), .03); },
        pulse: () => { frame(ch, 0, .25); gurdy(ch, 0, r, { a:.08, hold:.3, dec:.4, peak:.035, buzz:9 }); },
        snap: () => { frame(ch, 0, .3); air(ch, 0, { kind:'highpass', f:2600, dec:.03, peak:.2 }); lyre(ch, 20, hz(r, 7), .035); },
        float: () => [0, 3, 7].forEach((st, n) => lyre(ch, n*110, hz(r, st), .03)) })[k](); },
      held: (ch, p) => { const r = hz(D3, stepAt(PHRY, p)); sistrum(ch, 0, 4, 40, .025); sistrum(ch, HELD_C1 + 150, 4, 40, .025); frame(ch, HELD_C1, .22); lyre(ch, HELD_C1, r, .03); frame(ch, HELD_AT, .38); lyre(ch, HELD_AT, r, .045); },
      slip: (ch, p) => { const r = hz(D3, stepAt(PHRY, p)); gurdy(ch, 0, r, { a:.05, hold:.3, dec:.6, peak:.035 }); gurdy(ch, 350, hz(r, -1), { a:.05, hold:.3, dec:.7, peak:.03 }); },
      wince: ch => { frame(ch, SLIP_HIT, .6); air(ch, SLIP_HIT, { kind:'highpass', f:4200, a:.01, dec:.4, peak:.08 }); scream(ch, SLIP_HIT + 10, { pts:[[0, 450], [.06, 560], [.32, 320]], forms:[[850,1],[2500,.7],[4000,.4]], dist:2.5, rasp:.7, peak:.04 }); },
      /* pain: a hiss and the hurdy-gurdy grinding a semitone apart, and a shrieking, breath-torn scream; a heartbeat on the frame drum */
      pain: ch => { frame(ch, SLIP_HIT, 1); air(ch, SLIP_HIT, { kind:'highpass', f:4200, a:.02, dec:1, peak:.12 }); gurdy(ch, SLIP_HIT, D3, { a:.01, hold:.3, dec:.5, peak:.035, buzz:18 }); gurdy(ch, SLIP_HIT, hz(D3, 1), { a:.01, hold:.3, dec:.5, peak:.035, buzz:18 });
        scream(ch, SLIP_HIT + 15, { pts:[[0, 520], [.1, 930], [.5, 680], [1.25, 210]], forms:[[900,1],[2600,.8],[4200,.5]], formsTo:[[620,1],[1900,.6],[3600,.4]], dist:2.5, rasp:.75, wob:9, peak:.08 }); frame(ch, SLIP_HIT + 540, .55); frame(ch, SLIP_HIT + 790, .38); },
      lose: ch => { frame(ch, SLIP_HIT, .9); chant(ch, SLIP_HIT, D3/2*.75, { a:.08, hold:.7, dec:1.1 }); frame(ch, SLIP_HIT + 1440, .55); frame(ch, SLIP_HIT + 1690, .38); },
      adapt: ch => { frame(ch, 0, .7); air(ch, 0, { kind:'highpass', f:2600, dec:.03, peak:.4 }); chant(ch, 200, D3/2, { hold:2.2 }); gurdy(ch, 100, D3/2, { a:.3, hold:2.5, dec:.6, peak:.05, buzz:12 });
        PHRY.slice(0, 13).forEach((i, n) => gurdy(ch, 300 + n*125, hz(D3*2, i), { a:.02, hold:.12, dec:.08, peak:.035, buzz:14 })); sistrum(ch, 300, 28, 58, .045); [420,770,1050,1300,1500,1680,1820,1925].forEach((ms, i) => frame(ch, ms, .25 + i*.04)); frame(ch, STAMP_AT, .8); chant(ch, STAMP_AT, D3, { a:.1, hold:.6, dec:.8 }); },
      drain: ch => { air(ch, 0, { f:700, to:6000, q:2, a:DRAIN_MS/1000*.9, dec:.1, peak:.06 }); [0,520,900,1180,1390,1550].forEach((ms, i) => osc(ch, ms + 150, 90 + i*25, { dec:.12, peak:.1, to:180 + i*40 })); chant(ch, 200, D3/2*1.5, { a:1.2, hold:.4, dec:.4, peak:.05 });
        osc(ch, DRAIN_MS - 70, 900, { dec:.04, peak:.08, to:2200 }); air(ch, DRAIN_MS - 70, { f:2000, q:3, dec:.04, peak:.12 }); sistrum(ch, DRAIN_MS - 70, 4, 30, .05); },
      reveal: (ch, lv) => { const r = hz(D3, deg(PHRY, (lv - 1) % 7)); [0,150,300].forEach((ms, i) => frame(ch, ms, .4 + i*.15)); chant(ch, 300, r/2, { a:.15, hold:1.2, dec:1 }); gurdy(ch, 300, r, { a:.05, hold:1.2, dec:.6, peak:.06, buzz:12 }); sistrum(ch, 300, 12, 50, .045); },
      burst: (ch, lv, ts) => { const r = hz(D3, deg(PHRY, (lv - 1) % 7)); frame(ch, 0, .8); gurdy(ch, 0, r, { a:.02, hold:.6, dec:.6, peak:.05, buzz:13 }); air(ch, 0, { kind:'highpass', f:3000, to:9000, a:.02, dec:1, peak:.08 }); ts.forEach((ms, i) => lyre(ch, 80 + ms, hz(r*2, deg(PHRY, i % 15)), .045)); },
    },
    /* ---- the six new voices. Each is built round a sound mechanism timed to its own figure's motion, as the wheel's ratchet is to its
       spokes: the turn's sounds follow the drawing (0 to DRAW), the wind-up (DRAW to about 900 ms) and the impact (the hit cue); the
       adaptation's follow its own keyframes. Their wince, pain and lost level come from kit(); held and pokes are their own */
    spiral: Object.assign(kit(SPIRAL_KIT), {
      /* the fire runs out from the eye with a soft whirr (a whirling string toy); the coil winds in through the wind-up, the whirr tightening and
         quickening, and on the impact the spring lets go with a wobbling "boing" and the session's note */
      turn: (ch, p) => { const r = hz(DS, stepAt(DOR, p)); TICKS.forEach((ms, i) => stone(ch, ms, .1 + i*.012)); whirr(ch, DRAW, HIT - DRAW, { f:360, to:760, rate:8, rateTo:22, peak:.045, dec:.03 });
        WINDS.forEach((ms, i) => sproing(ch, ms, hz(DS, DOR[i + 2]), .008, .12)); requinta(ch, 0, r, { a:.5, hold:.15, dec:.3, peak:.012 }); BUILD.forEach((ms, i) => stone(ch, ms, .14 + i*.07)); },
      hit: (ch, p) => { const r = hz(DS, stepAt(DOR, p)); air(ch, -40, { kind:'highpass', f:1800, a:.002, dec:.04, peak:.05 }); stone(ch, 0, .5); drum(ch, 0, 52, .3, .6); sproing(ch, 0, r/2, .028, .7);
        requinta(ch, 20, r, { from:r*.96, hold:.3, dec:.6, peak:.04 }); requinta(ch, 20, r*2, { hold:.15, dec:.5, peak:.018 }); },
      slip: (ch, p) => { const r = hz(DS, stepAt(DOR, p)); whirr(ch, 0, 760, { f:720, to:240, rate:18, rateTo:4, peak:.06 }); sproing(ch, SLIP_HIT - 60, r/4, .03, .5); },
      held: (ch, p) => { const r = hz(DS, stepAt(DOR, p)); whirr(ch, 0, HELD_C1, { f:300, to:460, rate:6, rateTo:11, peak:.05 }); stone(ch, HELD_C1, .2); requinta(ch, HELD_C1, r, { hold:.15, dec:.4, peak:.03 }); whirr(ch, HELD_C1 + 120, HELD_AT - HELD_C1 - 120, { f:320, to:540, rate:7, rateTo:14, peak:.06 }); stone(ch, HELD_AT, .35); requinta(ch, HELD_AT, r, { hold:.3, dec:.8, peak:.042 }); },
      poke: (ch, s, i) => { const r = hz(DS, deg(DOR, i)); ({
        up: () => { whirr(ch, 0, 260, { f:300, to:820, rate:6, rateTo:20, peak:.06 }); requinta(ch, 240, r, { hold:.12, dec:.4, peak:.032 }); },
        down: () => { whirr(ch, 0, 300, { f:820, to:300, rate:20, rateTo:6, peak:.06 }); requinta(ch, 270, r/2, { hold:.12, dec:.5, peak:.032 }); },
        rattle: () => { [0, 60, 120, 180, 240].forEach(ms => stone(ch, ms, .18)); whirr(ch, 0, 300, { f:500, to:520, rate:14, rateTo:16, peak:.04 }); },
        land: () => { stone(ch, 0, .18); stone(ch, 430, .35); sproing(ch, 430, r/2, .03, .5); },
        squish: () => { stone(ch, 0, .3); sproing(ch, 60, r/4, .04, .6); },
        wobble: () => sproing(ch, 0, r/2, .045, .9),
        pulse: () => { stone(ch, 0, .25); requinta(ch, 0, r, { hold:.3, dec:.8, peak:.042 }); },
        snap: () => { stone(ch, 0, .4); requinta(ch, 20, hz(r, 7), { hold:.05, dec:.3, peak:.028 }); },
        float: () => [0, 3, 7].forEach((st, n) => requinta(ch, n*120, hz(r, st), { a:.04, hold:.1, dec:.5, peak:.024 })) })[s](); },
      /* the vortex: a creaking pull as it winds back, then the whirr races and climbs as it spins down into its eye, a hush at its smallest,
         and the spring lets go as it blooms out, landing with the stone and a chord on "Adapted" */
      adapt: ch => { const A = ADAPT_MS, SPIN = [[0, 0], [.1, -30, bez(.4, 0, .6, 1)], [.14, -30, x => x], [SPUN*.8, 560, bez(.5, 0, .6, 1)], [SPUN, 720, bez(.3, 0, .2, 1)], [1, 720, x => x]];
        stone(ch, 0, .5); requinta(ch, 0, DS, { hold:.3, dec:.8, peak:.035 }); passes(45, A, SPIN).forEach(ms => stone(ch, ms, .16)); passes(90, A, SPIN).forEach((ms, i) => drum(ch, ms, 90, .16 + Math.min(i, 8)*.025, .22));
        whirr(ch, A*.14, Math.round(A*SPUN*.8) - A*.14, { f:260, to:760, rate:5, rateTo:24, peak:.04, dec:.05 }); sproing(ch, Math.round(A*SPUN) - 40, DS/2, .04, 1);
        drum(ch, STAMP_AT, 40, .55, 1.4); stone(ch, STAMP_AT, .7); [[DS*2, .045], [DS, .032], [hz(DS, 7), .022]].forEach(([f, pk]) => requinta(ch, STAMP_AT + 60, f, { hold:.9, dec:.8, peak:pk })); },
      drain: ch => { whirr(ch, 0, DRAIN_MS*.8, { f:900, to:220, rate:30, rateTo:3, peak:.07 }); sproing(ch, DRAIN_MS*.8, DS/4, .03, .8); },
      reveal: (ch, lv) => { const r = hz(DS, deg(DOR, (lv - 1) % 5)); [0, 280].forEach(ms => stone(ch, ms, .5)); sproing(ch, 560, r/2, .045, .9); requinta(ch, 600, r, { hold:1, dec:1, peak:.05 }); },
      burst: (ch, lv, ts) => { const r = hz(DS, deg(DOR, (lv - 1) % 5)); stone(ch, 0, 1); sproing(ch, 0, r/2, .05, .9); ts.forEach((ms, i) => sproing(ch, 120 + ms, Math.min(hz(r, DOR[i % 7]), 900), .012, .3)); },
    }),
    oak: Object.assign(kit(OAK_KIT), {
      /* the nutrients climb from the soil as a run of soft water drops, rising in pitch, while the wood creaks under the crown's bend; each leaf
         that springs open pops softly in its turn (in time with the drawing), and the crown's sway lands on a woody knock and its ocarina note */
      turn: (ch, p) => { const r = hz(DO, stepAt(PENT, p)), before = Math.max(0, p - 1/N); TICKS.forEach((ms, i) => sap(ch, ms, 30, 1, .026, 240*Math.pow(1.12, i))); woodCreak(ch, DRAW, Math.round(TURN*WIND) - DRAW, 18, 46, .024);
        ocarina(ch, 0, r, { a:.5, hold:.15, dec:.3, peak:.012 }); BUILD.forEach((ms, i) => trunkTok(ch, ms, .14 + i*.08));
        const fresh = OAK_BUDS.map((_, j) => j).filter(j => OAK_LEAF_AT(j) > before + 1e-6 && OAK_LEAF_AT(j) <= p + 1e-6); /* the pops follow the leaves' own window (OAK_SPROUT_MS): at most 8, so a big step never runs on past the sway */
        const gap = Math.min(90, OAK_SPROUT_MS/Math.max(1, fresh.length)), every = Math.max(1, Math.ceil(fresh.length/8));
        fresh.forEach((j, n) => { if (!(n % every)) leafPop(ch, Math.round(DRAW*.85 + n*gap) + 150, hz(DO*2, PENT[(j*2) % PENT.length]), .022); }); },
      hit: (ch, p) => { const r = hz(DO, stepAt(PENT, p)); air(ch, -40, { f:1400, q:1.2, a:.002, dec:.04, peak:.04 }); trunkTok(ch, 0, .8); bombo(ch, 0, .45); rustle(ch, 20, 260, .02);
        ocarina(ch, 30, r, { from:r*.96, hold:.35, dec:.6, peak:.065 }); ocarina(ch, 30, r*2, { hold:.15, dec:.5, peak:.016 }); },
      slip: (ch, p) => { const r = hz(DO, stepAt(PENT, p)); woodCreak(ch, 0, 900, 40, 14, .03); rustle(ch, 200, 600, .016); ocarina(ch, SLIP_HIT - 200, r, { to:r*.75, hold:.25, dec:.6, peak:.03 }); },
      held: (ch, p) => { const r = hz(DO, stepAt(PENT, p)); woodCreak(ch, 0, HELD_C1, 18, 26, .022); trunkTok(ch, HELD_C1, .3); ocarina(ch, HELD_C1, r, { hold:.15, dec:.4, peak:.035 }); woodCreak(ch, HELD_C1 + 120, HELD_AT - HELD_C1 - 120, 20, 32, .025); trunkTok(ch, HELD_AT, .5); ocarina(ch, HELD_AT, r, { hold:.3, dec:.8, peak:.05 }); },
      poke: (ch, s, i) => { const r = hz(DO, deg(PENT, i)); ({
        up: () => { sap(ch, 0, 240, 5, .024, 260); ocarina(ch, 260, r, { hold:.12, dec:.4, peak:.035 }); },
        down: () => { woodCreak(ch, 0, 320, 30, 14, .025); ocarina(ch, 260, r/2, { hold:.12, dec:.5, peak:.035 }); },
        rattle: () => { [0, 90, 180, 270].forEach(ms => trunkTok(ch, ms, .2)); rustle(ch, 0, 420, .03); },
        land: () => { trunkTok(ch, 0, .2); trunkTok(ch, 430, .45); rustle(ch, 430, 200, .02); },
        squish: () => { trunkTok(ch, 0, .35); woodCreak(ch, 60, 260, 22, 12, .025); },
        wobble: () => { woodCreak(ch, 0, 500, 16, 30, .03); rustle(ch, 100, 400, .03); [0, 160, 320].forEach((ms, n) => leafPop(ch, ms, hz(r*2, PENT[n]), .024)); },
        pulse: () => { trunkTok(ch, 0, .3); ocarina(ch, 0, r, { hold:.3, dec:.8, peak:.045 }); },
        snap: () => { leafPop(ch, 0, hz(r, 7), .03); leafPop(ch, 90, hz(r, 12), .022); },
        float: () => [0, 2, 4].forEach((st, n) => leafPop(ch, n*110, hz(r*2, PENT[st]), .022)) })[s](); },
      /* the adaptation: the sap surges up in a long climbing run, the crown creaks and its leaves rush as it shakes harder and harder, and it
         lands on a big wooden drum and a held octave with "Adapted" */
      adapt: ch => { const A = ADAPT_MS; bombo(ch, 0, .5); ocarina(ch, 0, DO, { hold:.3, dec:.8, peak:.035 }); sap(ch, 0, Math.round(A*.14), 10, .028, 180);
        /* the crown's shake: a creak and a rush of leaves on each swing's far end, harder as it swings wider */
        [1, 2, 3, 4, 5, 6, 7, 8, 9].forEach(i => { const ms = Math.round(i/10*SPUN*A), w = [0, 3, 3, 3.5, 3.5, 4, 4, 3, 2.5, 1.5][i]/4; woodCreak(ch, ms - 60, 120, 20, 30, .012 + .012*w); rustle(ch, ms, 160, .008 + .012*w); trunkTok(ch, ms, .12 + .16*w); });
        bombo(ch, STAMP_AT, .8); drum(ch, STAMP_AT, 40, .35, 1.2); rustle(ch, STAMP_AT, 500, .026); ocarina(ch, STAMP_AT, DO*2, { from:DO*1.94, hold:1, dec:.9, peak:.06 }); ocarina(ch, STAMP_AT, DO, { hold:1, dec:.9, peak:.042 }); },
      drain: ch => { rustle(ch, 0, DRAIN_MS*.9, .02); woodCreak(ch, 300, 1200, 30, 12, .02); [4, 2, 0].forEach((st, n) => ocarina(ch, 300 + n*450, hz(DO, PENT[st]), { hold:.12, dec:.4, peak:.028 })); },
      reveal: (ch, lv) => { const r = hz(DO, deg(PENT, (lv - 1) % 5)); [0, 280].forEach(ms => trunkTok(ch, ms, .5)); bombo(ch, 560, .7); ocarina(ch, 560, r, { hold:1.1, dec:1, peak:.06 }); ocarina(ch, 560, r/2, { hold:1.1, dec:1, peak:.032 }); },
      burst: (ch, lv, ts) => { const r = hz(DO, deg(PENT, (lv - 1) % 5)); bombo(ch, 0, .9); ocarina(ch, 0, r, { hold:.4, dec:.8, peak:.05 }); ts.forEach((ms, i) => leafPop(ch, 100 + ms, Math.min(hz(r*2, PENT[i % 5]), 1300), .02)); },
    }),
    maze: Object.assign(kit(MAZE_KIT), {
      /* the walker's footsteps along the path while it is drawn (as many as the walk is long), the carved stone gathering with a low grind
         through the wind-up, and the session's stone struck on the impact, its echoes coming back off the walls. Reaching the centre: the heart
         catches fire with a deep boom, and a ping for each ring of light rippling out */
      turn: (ch, p) => { const r = hz(DM, stepAt(AEO, p)); TICKS.forEach((ms, i) => steps(ch, ms, .16 + .03*(i % 2) + i*.015)); pebbles(ch, DRAW, 260, .012); WINDS.forEach((ms, i) => notch(ch, ms, 480 + i*60, .016));
        horn(ch, 0, r/2, { a:.5, hold:.15, dec:.3, peak:.01 }); BUILD.forEach((ms, i) => drum(ch, ms, 70, .1 + i*.04, .16));
        if (p >= 1){ const at = Math.round(DRAW*.75); ignite(ch, at, .6); [0, 1, 2].forEach(i => litho(ch, at + 120 + i*170, hz(DM*2, [0, 7, 12][i]), .026, .9)); } },
      hit: (ch, p) => { const r = hz(DM, stepAt(AEO, p)); air(ch, -40, { kind:'lowpass', f:1200, a:.002, dec:.04, peak:.05 }); steps(ch, 0, .45); drum(ch, 0, 50, .22, .7); echoStone(ch, 0, r, .045, 1.2); litho(ch, 10, r*2, .018, .8); },
      slip: (ch, p) => { const r = hz(DM, stepAt(AEO, p)); for (let k = 0; k < 5; k++) steps(ch, 150 + k*160, .2 - k*.02); pebbles(ch, 0, 500, .02); echoStone(ch, SLIP_HIT, r/2, .035, .9); },
      held: (ch, p) => { const r = hz(DM, stepAt(AEO, p)); [0, 140].forEach(ms => steps(ch, ms, .16)); steps(ch, HELD_C1, .3); litho(ch, HELD_C1, r, .03, .8); [HELD_C1 + 200, HELD_C1 + 300].forEach(ms => steps(ch, ms, .18)); steps(ch, HELD_AT, .5); echoStone(ch, HELD_AT, r, .045, 1.2); },
      poke: (ch, s, i) => { const r = hz(DM, deg(AEO, i)); ({
        up: () => { [0, 90, 180].forEach((ms, n) => steps(ch, ms, .14 + n*.04)); echoStone(ch, 240, r, .03, .7); },
        down: () => { pebbles(ch, 0, 260, .022); echoStone(ch, 200, r/2, .03, .8); },
        rattle: () => { [0, 70, 140, 210, 280].forEach(ms => steps(ch, ms, .2)); pebbles(ch, 0, 380, .03); },
        land: () => { steps(ch, 0, .15); steps(ch, 430, .3); echoStone(ch, 430, r/2, .02, .6); },
        squish: () => { air(ch, 0, { kind:'lowpass', f:140, to:240, q:2, a:.08, dec:.2, peak:.025 }); steps(ch, 120, .28); },
        wobble: () => [0, 150, 300].forEach((ms, n) => { notch(ch, ms, 520 + n*60, .05); litho(ch, ms, hz(r, [0, 3, 7][n]), .014, .5); }),
        pulse: () => { ignite(ch, 0, .15); litho(ch, 250, r, .025, 1); },
        snap: () => { notch(ch, 0, 700, .03); echoStone(ch, 30, hz(r, 7), .025, .5); },
        float: () => [0, 1, 2].forEach(n => litho(ch, n*130, hz(r, [0, 7, 12][n]), .026, .8)) })[s](); },
      /* the adaptation: a combination lock. Each ring clicks at every notch it passes (60°), pitched by the ring (the inner ones higher and
         faster, the next one turning the other way), then the lock clunks into line, the heart flares and the light rings out again */
      adapt: ch => { steps(ch, 0, .5); horn(ch, 0, DM/2, { hold:.3, dec:.8, peak:.03 });
        MZ_W.forEach((_, i) => { const d = (i % 2 ? -1 : 1)*360*(i + 1)/2, SPIN = [[0, 0], [.12, -d*.05, x => x], [SPUN, d, bez(.45, 0, .3, 1)], [1, d, x => x]].map(([u, a, e]) => [u, Math.abs(a), e]);
          passes(60, ADAPT_MS, SPIN).forEach(ms => notch(ch, ms, 430 + i*95, .024 + i*.003)); if (i === 0) passes(90, ADAPT_MS, SPIN).forEach((ms, n) => drum(ch, ms, 75, .16 + Math.min(n, 6)*.03, .2)); });
        drum(ch, STAMP_AT - 60, 44, .45, .9); ignite(ch, STAMP_AT - 60, .9); [0, 1, 2].forEach(i => litho(ch, STAMP_AT + 60 + i*170, hz(DM*2, [0, 7, 12][i]), .035, 1.1)); horn(ch, STAMP_AT, DM/2, { hold:.8, dec:.8, peak:.045 }); },
      drain: ch => { const n = 10; for (let k = 0; k < n; k++) steps(ch, 100 + k*(DRAIN_MS*.8/n)*(1 + k*.05), .22 - k*.015); horn(ch, 400, DM/2, { a:.6, hold:.4, dec:.8, peak:.025, to:DM*.4 }); },
      reveal: (ch, lv) => { const r = hz(DM, deg(AEO, (lv - 1) % 5)); [0, 280].forEach(ms => steps(ch, ms, .5)); echoStone(ch, 560, r, .065, 1.6); horn(ch, 560, r/2, { hold:.8, dec:.8, peak:.04 }); },
      burst: (ch, lv, ts) => { const r = hz(DM, deg(AEO, (lv - 1) % 5)); ignite(ch, 0, .8); echoStone(ch, 0, r, .05, 1.2); ts.forEach((ms, i) => notch(ch, 100 + ms, 450 + (i % 5)*90, .018)); },
    }),
    torc: Object.assign(kit(TORC_KIT), {
      /* a stylus scratching each new glyph into the gold, in time with the writing (both sides at once), the weight's hum as it swings back
         through the wind-up, and a heavy gold gong on the impact */
      turn: (ch, p) => { const r = hz(DT, stepAt(LYD, p)), n = Math.round(p*TQ_NG) - Math.round(Math.max(0, p - 1/N)*TQ_NG), gap = Math.round(DRAW*.55/Math.max(1, Math.ceil(TQ_NG/N)));
        for (let k = 0; k < n; k++){ const at = Math.round(DRAW*.1) + k*gap; scribe(ch, at, .026); scribe(ch, at + Math.round(DRAW*.12), .018); }
        WINDS.forEach((ms, i) => chime(ch, ms, hz(DT*2, LYD[i]), .007 + i*.0015, .35)); swingHum(ch, DRAW, DT/2, Math.round(TURN*WIND) - DRAW + 120, .014); rimSong(ch, 0, r, DRAW, { rate:2, rateTo:3, peak:.008 });
        BUILD.forEach((ms, i) => clank(ch, ms, .1 + i*.06)); },
      hit: (ch, p) => { const r = hz(DT, stepAt(LYD, p)); fm(ch, -40, 1900, { ratio:3.1, index:2, dec:.04, peak:.05 }); clank(ch, 0, .5); gong(ch, 0, r/2, .055, 2.4); chime(ch, 30, r, .026, 1.4); chime(ch, 30, r*2, .01, .9); },
      slip: (ch, p) => { const r = hz(DT, stepAt(LYD, p)); for (let k = 0; k < 4; k++) scribe(ch, 100 + k*110, .012); swingHum(ch, 400, DT/2, 700, .018); gong(ch, SLIP_HIT, r/4, .028, 1.6); },
      held: (ch, p) => { const r = hz(DT, stepAt(LYD, p)); scribe(ch, 0, .016); gong(ch, HELD_C1, r/2, .03, 1); scribe(ch, HELD_C1 + 160, .014); gong(ch, HELD_AT, r/2, .045, 2); },
      poke: (ch, s, i) => { const r = hz(DT, deg(LYD, i)); ({
        up: () => { swingHum(ch, 0, r/2, 300, .02); chime(ch, 260, r, .028, 1); },
        down: () => { swingHum(ch, 0, r/2, 300, .018); gong(ch, 250, r/4, .03, 1.2); },
        rattle: () => [0, 70, 140, 210].forEach((ms, n) => { scribe(ch, ms, .02); chime(ch, ms, hz(r*2, LYD[n]), .008, .3); }),
        land: () => { clank(ch, 0, .15); clank(ch, 430, .3); gong(ch, 430, r/2, .025, 1); },
        squish: () => { clank(ch, 0, .3); swingHum(ch, 80, r/4, 260, .02); },
        wobble: () => { swingHum(ch, 0, r/2, 600, .02); chime(ch, 300, r, .018, .8); },
        pulse: () => gong(ch, 0, r/2, .045, 1.8),
        snap: () => { scribe(ch, 0, .02); chime(ch, 30, hz(r, 7), .025, .7); },
        float: () => [0, 4, 7].forEach((st, n) => chime(ch, n*120, hz(r, st), .02, 1)) })[s](); },
      /* the adaptation: gold slides on gold as the ends glide round, a shimmer as the inscription lights, the rim sings, its beat quickening as
         the light runs round and it rolls, and a deep gong and a gold chord land with "Adapted" */
      adapt: ch => { const A = ADAPT_MS, ROLL = [[0, 0], [.28, 0, x => x], [SPUN, 360, bez(.45, 0, .25, 1)], [1, 360, x => x]]; gong(ch, 0, DT/2, .035, 1.6); slide(ch, A*.1, A*.18, .02); clank(ch, Math.round(A*.28), .6);
        passes(30, A, ROLL).forEach((ms, i) => chime(ch, ms, hz(DT*2, LYD[i % LYD.length]), .012, .5)); passes(90, A, ROLL).forEach((ms, i) => clank(ch, ms, .2 + i*.06)); rimSong(ch, A*.32, DT, A*(SPUN - .32) + 200, { rate:2, rateTo:11, peak:.018 });
        drum(ch, STAMP_AT, 42, .7, 1.4); gong(ch, STAMP_AT, DT/2, .07, 3); [0, 4, 7, 12].forEach(st => chime(ch, STAMP_AT, hz(DT, st), .03, 2.4)); },
      drain: ch => { rimSong(ch, 0, DT, DRAIN_MS*.8, { rate:9, rateTo:2, peak:.02 }); gong(ch, DRAIN_MS*.7, DT/4, .035, 2); },
      reveal: (ch, lv) => { const r = hz(DT, deg(LYD, (lv - 1) % 5)); [0, 140, 280].forEach(ms => scribe(ch, ms, .016)); gong(ch, 560, r/2, .06, 2.6); chime(ch, 560, r, .04, 2.2); },
      burst: (ch, lv, ts) => { const r = hz(DT, deg(LYD, (lv - 1) % 5)); gong(ch, 0, r/2, .06, 2.4); ts.forEach((ms, i) => scribe(ch, 100 + ms, .012)); },
    }),
    rose: Object.assign(kit(ROSE_KIT), {
      /* a soft swell breathing in as it closes and turns back through the wind-up, and a Celtic harp chord as it opens to the sun on the impact,
         the session's petal on top */
      turn: (ch, p) => { const r = hz(DR, stepAt(ION, p)); TICKS.forEach((ms, i) => harp(ch, ms, hz(DR*2, ION[i]), .012 + i*.002, .5)); swell(ch, DRAW - 100, r/2, HIT - DRAW + 60, .014);
        WINDS.forEach((ms, i) => harp(ch, ms, hz(DR*2, ION[5 - i]), .008, .3)); BUILD.forEach((ms, i) => frame(ch, ms, .1 + i*.06)); },
      hit: (ch, p) => { const r = hz(DR, stepAt(ION, p)); air(ch, -40, { f:2400, q:1, a:.002, dec:.04, peak:.03 }); frame(ch, 0, .4); drum(ch, 0, 56, .3, .6); strum(ch, 0, r/2, [0, 4, 7, 12], 26, .042, 2.2); harp(ch, 40, r*2, .016, 1.4); },
      slip: (ch, p) => { const r = hz(DR, stepAt(ION, p)); strum(ch, 150, r/2, [12, 7, 4, 0], 70, .03, 1.6); swell(ch, 600, r/4, 900, .012); },
      held: (ch, p) => { const r = hz(DR, stepAt(ION, p)); swell(ch, 0, r/2, HELD_C1, .012); frame(ch, HELD_C1, .18); harp(ch, HELD_C1, r, .035, 1); swell(ch, HELD_C1 + 120, r/2, HELD_AT - HELD_C1 - 120, .014); frame(ch, HELD_AT, .3); harp(ch, HELD_AT, r, .05, 2); },
      poke: (ch, s, i) => { const r = hz(DR, deg(ION, i)); ({
        up: () => strum(ch, 0, r/2, [0, 4, 7, 12], 45, .035, 1.4),
        down: () => strum(ch, 0, r/2, [12, 7, 4, 0], 45, .035, 1.4),
        rattle: () => [0, 60, 120, 180, 240].forEach((ms, n) => harp(ch, ms, hz(r, [0, 2, 4, 2, 0][n]), .022, .6)),
        land: () => { frame(ch, 0, .15); frame(ch, 430, .35); harp(ch, 430, r/2, .035, 1.2); },
        squish: () => { frame(ch, 0, .3); swell(ch, 60, r/4, 300, .014); },
        wobble: () => [0, 180, 360].forEach((ms, n) => harp(ch, ms, hz(r, n % 2 ? 2 : 0), .028, .8)),
        pulse: () => { frame(ch, 0, .25); harp(ch, 0, r, .045, 1.8); },
        snap: () => harp(ch, 0, hz(r, 7), .035, .6),
        float: () => { swell(ch, 0, r/2, 400, .012); harp(ch, 380, hz(r, 12), .025, 1.6); } })[s](); },
      /* the adaptation: a harp note each time a petal passes the top as it turns twice like a sun wheel (faster as it speeds up), and a full
         harp chord with a soft big drum on "Adapted" */
      adapt: ch => { const SPIN = [[0, 0], [.1, -24, bez(.4, 0, .6, 1)], [.14, -24, x => x], [SPUN, 720, bez(.45, 0, .3, 1)], [1, 720, x => x]]; frame(ch, 0, .5); harp(ch, 0, DR/2, .04, 2);
        passes(60, ADAPT_MS, SPIN).forEach((ms, i) => harp(ch, ms, hz(DR, ION[i % 6]), .02, .9)); passes(120, ADAPT_MS, SPIN).forEach((ms, i) => frame(ch, ms, .16 + i*.03)); swell(ch, 300, DR/2, ADAPT_MS*SPUN - 300, .012);
        drum(ch, STAMP_AT, 44, .7, 1.2); frame(ch, STAMP_AT, .7); strum(ch, STAMP_AT, DR/2, [0, 4, 7, 12, 16], 30, .04, 2.8); },
      drain: ch => { strum(ch, 0, DR/2, [16, 12, 7, 4, 0], 260, .028, 1.6); },
      reveal: (ch, lv) => { const r = hz(DR, deg(ION, (lv - 1) % 5)); [0, 280].forEach(ms => frame(ch, ms, .3)); frame(ch, 560, .6); strum(ch, 560, r/2, [0, 4, 7, 12], 30, .05, 2.4); },
      burst: (ch, lv, ts) => { const r = hz(DR, deg(ION, (lv - 1) % 5)); frame(ch, 0, .7); harp(ch, 0, r, .05, 2); ts.forEach((ms, i) => harp(ch, 100 + ms, Math.min(hz(r, ION[i % 6]), 1100), .018, .7)); },
    }),
    tetra: Object.assign(kit(TETRA_KIT), {
      /* a watermill: the water runs to the wheel while the fire runs out along an arm, the wooden pawl clacks over two teeth as it winds back,
         and the quarter lands with a heavy wooden clunk and the session's note on the clarinet */
      turn: (ch, p) => { const r = hz(DV, stepAt(HMIN, p)); water(ch, 0, DRAW + 200, .012); TICKS.forEach((ms, i) => osc(ch, ms, 600 + i*70, { a:.003, dec:.06, peak:.012 + i*.002, to:900 + i*90 }));
        WINDS.forEach((ms, i) => pawl(ch, ms, .022 + i*.004)); acordeon(ch, 0, r/2, [0], { a:.5, hold:.15, dec:.3, peak:.01 }); BUILD.forEach((ms, i) => clunk(ch, ms, .12 + i*.07)); },
      hit: (ch, p) => { const r = hz(DV, stepAt(HMIN, p)); pawl(ch, -30, .05); clunk(ch, 0, .8); drum(ch, 0, 46, .35, .7); clarinete(ch, 40, r, { from:r*.96, hold:.3, dec:.5, peak:.05 }); clarinete(ch, 40, r*2, { hold:.15, dec:.4, peak:.016 }); },
      slip: (ch, p) => { const r = hz(DV, stepAt(HMIN, p)); water(ch, 0, 900, .014); [200, 420, 640].forEach(ms => pawl(ch, ms, .028)); clunk(ch, SLIP_HIT, .5); clarinete(ch, SLIP_HIT + 40, r, { to:r*.75, hold:.25, dec:.5, peak:.03 }); },
      held: (ch, p) => { const r = hz(DV, stepAt(HMIN, p)); pawl(ch, 0, .03); clunk(ch, HELD_C1, .3); clarinete(ch, HELD_C1, r, { hold:.15, dec:.4, peak:.032 }); pawl(ch, HELD_C1 + 150, .03); clunk(ch, HELD_AT, .5); clarinete(ch, HELD_AT, r, { hold:.3, dec:.8, peak:.045 }); },
      poke: (ch, s, i) => { const r = hz(DV, deg(HMIN, i)); ({
        up: () => { [0, 90, 180].forEach(ms => pawl(ch, ms, .03)); clarinete(ch, 220, r, { hold:.12, dec:.4, peak:.032 }); },
        down: () => { [0, 120].forEach(ms => pawl(ch, ms, .03)); clunk(ch, 240, .35); },
        rattle: () => [0, 60, 120, 180, 240, 300].forEach(ms => { pawl(ch, ms, .05); clunk(ch, ms, .1); }),
        land: () => { clunk(ch, 0, .2); clunk(ch, 430, .45); },
        squish: () => { clunk(ch, 0, .35); water(ch, 60, 300, .014); },
        wobble: () => { water(ch, 0, 600, .02); [0, 200, 400].forEach(ms => pawl(ch, ms, .035)); clarinete(ch, 150, r, { hold:.15, dec:.4, peak:.025 }); },
        pulse: () => { clunk(ch, 0, .3); clarinete(ch, 0, r, { hold:.3, dec:.8, peak:.042 }); },
        snap: () => { pawl(ch, 0, .04); clunk(ch, 40, .3); },
        float: () => { water(ch, 0, 400, .012); clarinete(ch, 300, hz(r, 7), { hold:.2, dec:.6, peak:.028 }); } })[s](); },
      /* the adaptation: the water rushes as the wheel takes it; each of the eight quarter steps is a pawl and a clunk (faster and faster, as the
         steps are), then the millstone grinds and the accordion's chord lands with "Adapted" */
      adapt: ch => { const steps = [.17, .28, .37, .44, .49, .53, .555, SPUN]; clunk(ch, 0, .5); clarinete(ch, 0, DV, { hold:.3, dec:.6, peak:.03 }); water(ch, 0, ADAPT_MS*SPUN, .018);
        steps.forEach((o, i) => { const at = Math.round(o*ADAPT_MS); pawl(ch, at - 70, .03); clunk(ch, at, .35 + i*.06); drum(ch, at, 80, .12 + i*.03, .2); });
        drum(ch, STAMP_AT, 40, .8, 1.3); millstone(ch, STAMP_AT, 1400, .03); acordeon(ch, STAMP_AT, DV/2, [0, 3, 7, 12], { hold:.9, dec:.9, peak:.055 }); clarinete(ch, STAMP_AT, DV*2, { hold:.9, dec:.8, peak:.035 }); },
      drain: ch => { water(ch, 0, DRAIN_MS*.8, .014); millstone(ch, 200, 1400, .025); },
      reveal: (ch, lv) => { const r = hz(DV, deg(HMIN, (lv - 1) % 5)); [0, 280].forEach(ms => clunk(ch, ms, .45)); clunk(ch, 560, .9); clarinete(ch, 560, r, { hold:1, dec:1, peak:.05 }); acordeon(ch, 560, r/2, [0, 7], { hold:1, dec:1, peak:.035 }); },
      burst: (ch, lv, ts) => { const r = hz(DV, deg(HMIN, (lv - 1) % 5)); clunk(ch, 0, 1); clarinete(ch, 0, r, { hold:.4, dec:.8, peak:.045 }); ts.forEach(ms => pawl(ch, 100 + ms, .022)); },
    }),
    dna: Object.assign(kit(DNA_KIT), {
      /* the pairs latch up the strand as they join, climbing its four letters; the thread is wound tight through the wind-up, and a heartbeat builds
         to the impact, where it is let go into the session's note on glass */
      turn: (ch, p) => { const r = hz(DD, stepAt(ACGT, p)); TICKS.forEach((ms, i) => latch(ch, ms, hz(DD*2, ACGT[i]), .028 + i*.004)); thread(ch, DRAW, HIT - DRAW - 20, r/2, r*.94, .022);
        WINDS.forEach((ms, i) => latch(ch, ms, hz(DD, ACGT[5 - i]), .016)); BUILD.forEach((ms, i) => pulseBeat(ch, ms, .12 + i*.08)); },
      hit: (ch, p) => { const r = hz(DD, stepAt(ACGT, p)); latch(ch, -24, r*2, .05); pulseBeat(ch, 0, .9); drum(ch, 0, 48, .34, .7); pulseBeat(ch, 170, .4); glass(ch, 0, r, .062, 2); glass(ch, 40, hz(r, 7), .024, 1.6); glass(ch, 80, r/2, .03, 2.2); },
      slip: (ch, p) => { const r = hz(DD, stepAt(ACGT, p)); zip(ch, 0, 620, 7, false, .026); thread(ch, 640, SLIP_HIT - 660, r, r*.6, .02); pulseBeat(ch, SLIP_HIT, .5); glass(ch, SLIP_HIT + 40, r, .03, .9, r*.75); },
      held: (ch, p) => { const r = hz(DD, stepAt(ACGT, p)); thread(ch, 0, HELD_C1, r/2, r*.7, .016); pulseBeat(ch, HELD_C1, .3); glass(ch, HELD_C1, r, .034, .8); thread(ch, HELD_C1 + 110, HELD_AT - HELD_C1 - 120, r/2, r*.75, .02); pulseBeat(ch, HELD_AT, .5); glass(ch, HELD_AT, r, .05, 1.8); },
      poke: (ch, s, i) => { const r = hz(DD, deg(ACGT, i)); ({
        up: () => { zip(ch, 0, 240, 4, true, .042); glass(ch, 240, r, .058, .9); },
        down: () => { zip(ch, 0, 240, 4, false, .042); glass(ch, 240, r/2, .04, .9); },
        rattle: () => zip(ch, 0, 420, 9, true, .03),
        land: () => { pulseBeat(ch, 0, .2); pulseBeat(ch, 430, .45); glass(ch, 430, r, .054, .9); },
        squish: () => { pulseBeat(ch, 0, .35); glass(ch, 80, r/2, .054, .6, r); },
        wobble: () => [0, 200, 400].forEach((ms, n) => glass(ch, ms, hz(r, n % 2 ? 2 : 0), .03, .5)),
        pulse: () => { thread(ch, 0, 240, r/2, r, .035); heartbeat(ch, 240, .35); glass(ch, 240, r, .058, 1.2); },
        snap: () => { zip(ch, 0, 200, 4, false, .042); zip(ch, 340, 120, 4, true, .054); },
        float: () => [0, 3, 10].forEach((st, n) => glass(ch, n*130, hz(r, st), .045, 1.1)) })[s](); },
      /* the adaptation: a pair latches each time a backbone passes the front as it spins (faster as it speeds up) over a racing heartbeat, the thread
         winds up and up, and it is let go into all four letters at once on "Adapted" */
      adapt: ch => { const SPIN = [[0, 0], [.1, -40, bez(.4, 0, .6, 1)], [.14, -40, x => x], [SPUN, 1094, bez(.45, 0, .3, 1)], [1, 1080, x => x]]; heartbeat(ch, 0, .6); glass(ch, 0, DD/2, .05, 2);
        passes(60, ADAPT_MS, SPIN).forEach((ms, i) => latch(ch, ms, hz(DD, ACGT[i % 9]), .03)); [420, 760, 1040, 1270, 1460, 1610, 1740].forEach((ms, i) => pulseBeat(ch, ms, .18 + i*.04)); thread(ch, 500, STAMP_AT - 540, DD/2, DD*1.9, .024);
        drum(ch, STAMP_AT, 42, .52, 1.2); heartbeat(ch, STAMP_AT, .6); [0, 3, 10, 14, 24].forEach((st, n) => glass(ch, STAMP_AT + n*26, hz(DD, st), .032 - n*.003, 2.6)); glass(ch, STAMP_AT, DD/2, .04, 2.8); },
      drain: ch => { zip(ch, 0, DRAIN_MS*.75, 12, false, .018); [300, 1000, 1700].forEach((ms, i) => heartbeat(ch, ms, .3 - i*.05)); },
      reveal: (ch, lv) => { const r = hz(DD, deg(ACGT, (lv - 1) % 5)); heartbeat(ch, 0, .45); pulseBeat(ch, 560, .9); [0, 3, 7].forEach((st, n) => glass(ch, 560 + n*30, hz(r, st), .046 - n*.008, 2.6)); },
      burst: (ch, lv, ts) => { const r = hz(DD, deg(ACGT, (lv - 1) % 5)); pulseBeat(ch, 0, 1); glass(ch, 0, r, .055, 2.2); ts.forEach((ms, i) => latch(ch, 100 + ms, hz(DD*2, ACGT[i % 7]), .022)); },
    }),
  };
  const play = (c, cue, ...a) => { if (!ready()) return; try { V[c.o.voice][cue](chans[c.o.voice], ...a); } catch (e) { console.error(`sound ${cue} failed`, e); } };
  return {
    get on(){ return on; },
    set on(v){ on = v; }, 
    wake: () => { ready(); },
    turn: c => play(c, 'turn', state(c).p), held: c => play(c, 'held', state(c).p), poke: (c, kind, note) => play(c, 'poke', kind, note), hit: c => play(c, 'hit', state(c).p), slip: (c, level) => { play(c, 'slip', state(c).p); if (level){ play(c, 'pain'); play(c, 'lose'); } else play(c, 'wince'); },
    adapt: c => play(c, 'adapt'), drain: c => play(c, 'drain'), reveal: c => play(c, 'reveal', state(c).lv),
    /* one tick per session of the cycle in the mascot's own voice (at most 24, spread over the same time as the rings) */
    burst(c, n){ const span = Math.min(n, 240) * Math.min(130, 1300 / Math.max(n, 1)), m = Math.min(n, 24); play(c, 'burst', state(c).lv, Array.from({ length: m }, (_, i) => m > 1 ? i*span/m : 0)); },
  };
})();
/* ---- new mascots: each is an option object like the four above (see spec 8, "A mascot"). Built on grow/slam, so the 62% impact and the slip's
   SLIP_HIT come from the shared timing */
const px = v => `${v.toFixed(2)}px`;
const moving = () => (MODE === 'turn' || MODE === 'slip') && !RM;
/* the shared turn of a part: still while the progress is drawn, a wind-up (a), the impact past the mark at 62% (b), a settle (c). A slip plays it in reverse */
const beat = (el, a, b, c) => { if (!moving()) return; const slip = MODE === 'slip', [x, y] = slip ? [b, a] : [a, b];
  el.animate([{transform:'none'},{transform:'none',offset:DRAWN},{transform:x,offset:WIND,easing:'linear'},{transform:x,offset:WIND+.02,easing:'cubic-bezier(.7,0,1,.6)'},{transform:y,offset:.64,easing:'cubic-bezier(.2,.6,.4,1)'},{transform:c,offset:.8,easing:'ease-in-out'},{transform:'none'}],{duration: slip ? SLIP : TURN}); };
/* a white spark at the head of the fire, as on the triskele */
const spark = (el, was) => { if (moving() && was !== undefined && was !== el._v) el.animate([{opacity:0},{opacity:1,offset:.04},{opacity:1,offset:DRAWN},{opacity:0,offset:DRAWN+.08},{opacity:0}],{duration: MODE === 'slip' ? SLIP : TURN}); };
const ringPop = el => { if (!el || RM) return; el.style.transformBox = 'fill-box'; el.style.transformOrigin = '50% 50%'; el.animate([{opacity:0,transform:'scale(1.25)'},{opacity:1,transform:'scale(.97)',offset:.6},{opacity:.8,transform:'scale(1)'}],{duration:900,delay:250,fill:'backwards',easing:'cubic-bezier(.2,.8,.3,1)'}); };
const glow = r => r.querySelector('.stage > svg:not(.rune)').animate([{filter:'none'},{filter:'drop-shadow(0 0 14px rgb(var(--red-rgb) / 100%))',offset:.3},{filter:'drop-shadow(0 0 14px rgb(var(--red-rgb) / 100%))',offset:.75},{filter:'none'}],{duration:1900});
const LVTEXT = (y = 12) => `<text data-k="lv" y="${y}" text-anchor="middle" font-family="Grenze,serif" font-size="34" font-weight="700" fill="${BASE_RED}">I</text>`;
const PIV = (k, inner, cls = '') => `<g class="piv${cls}" data-k="${k}"><circle r="150" fill="none"/>${inner}</g>`;

/* castro spiral: the single spiral of Galician rock art and castro stones. One big, even spiral with few turns (2.35), wide at its open end
   and narrow at its eye, carved with a groove along its middle; the fire runs from the eye outward */
const SP_R0 = 25, SP_R1 = 112, SP_T = 3, SP_N = 360;
/* a hand-drawn line: the radius wanders a little, as a pen's would */
const spAt = s => { const th = -Math.PI/2 + s*SP_T*2*Math.PI, r = SP_R0 + (SP_R1 - SP_R0)*s + 1.6*Math.sin(2.3*th + .7) + 1.1*Math.sin(5.1*th + 2); return [r*Math.cos(th), r*Math.sin(th)]; };
/* the band swells from the eye outward and tapers again into a pointed tail, like a comma or a La Tène whirl */
/* a brush stroke: it starts fine at the eye, swells to its full weight and lifts off at the end */
const spW = s => { const up = 4 + 7*Math.min(1, s/.25), tail = s > .9 ? 1 - .75*Math.pow((s - .9)/.1, 1.3) : 1; return up*tail; };
const SP_LINE = Array.from({ length: SP_N + 1 }, (_, k) => spAt(k/SP_N));
const SP_D = 'M' + SP_LINE.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join('L');
const spSide = (k, side) => { const s = k/SP_N, [x, y] = spAt(s), [x2, y2] = spAt(Math.min(1, s + .003)), [x0, y0] = spAt(Math.max(0, s - .003)), dx = x2 - x0, dy = y2 - y0, n = Math.hypot(dx, dy) || 1, w = spW(s)/2*side;
  return [+(x - dy/n*w).toFixed(2), +(y + dx/n*w).toFixed(2)]; };
const SP_SHAPE = (() => { const L = [], Rr = []; for (let k = 0; k <= SP_N; k += 2){ L.push(spSide(k, 1)); Rr.unshift(spSide(k, -1)); }
  /* a round cap at the eye: half a circle of the band's width round its start */
  const [ix, iy] = spAt(0), [jx, jy] = spAt(.01), w = spW(0)/2, a0 = Math.atan2(jy - iy, jx - ix), cap = [];
  for (let q = 1; q < 8; q++){ const a = a0 - Math.PI/2 - q*Math.PI/8; cap.push([+(ix + w*Math.cos(a)).toFixed(2), +(iy + w*Math.sin(a)).toFixed(2)]); }
  return 'M' + L.concat(Rr, cap).map(p => p.join(' ')).join('L') + 'Z'; })();
const SP_END = spAt(1).map(v => v.toFixed(1));
const SP_RINGS = [126,133,140,147].map((r, i) => `<circle class="fade" data-k="sr${i}" r="${r}" fill="none" stroke="${BONE}" stroke-width="${3 - i*.5}" stroke-linecap="round" stroke-dasharray="${i % 2 ? '1 8' : '9 7'}" opacity="0"/>`).join('');
const SPIRAL = { voice:'spiral', kick:'Castro spiral, Galician rock art', name:'Spiral', seed:'', sw:'20%', lvInHeart:true,
  desc:'The single spiral carved on Galician rocks and castro stones. Every stronger session winds it tight and lets it spring as fire runs further out from its eye. When the fire reaches the open end you have adapted; each level carves another ring round it.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><defs><clipPath id="spclip"><path d="${SP_SHAPE}"/></clipPath></defs><g class="breathe piv"><circle r="150" fill="none"/>${SP_RINGS}${SP_TIERS()}${PIV('spin', PIV('coil', `<path d="${SP_SHAPE}" fill="${BONE}" stroke="${BONE}" stroke-width=".6" stroke-linejoin="round"/><g clip-path="url(#spclip)"><path class="flick" data-k="sf" d="${SP_D}" fill="none" stroke="${BASE_RED}" stroke-width="20" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/></g>
<circle class="fade" data-k="cup" cx="${SP_END[0]}" cy="${SP_END[1]}" r="0" fill="${BONE}"/>
<path data-k="sk" d="${SP_D}" fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" pathLength="100" stroke-dasharray="3 300" stroke-dashoffset="3" opacity="0" style="filter:drop-shadow(0 0 6px var(--red))"/>`))}</g>${LVTEXT()}</svg>`,
  draw(r, st){ const { p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    const sk = $(r,'sk'), was = sk._v, f = MODE === 'reset' ? slam : grow;
    f($(r,'sf'),'strokeDashoffset',100*(1-p),px); f(sk,'strokeDashoffset',3-100*p,px); spark(sk, was);
    /* a turn winds the spiral in on itself and lets it spring out with the fire; it is not the triskele's whip round */
    beat($(r,'coil'), 'rotate(-14deg) scale(.88)', 'rotate(5deg) scale(1.07)', 'rotate(-1.5deg) scale(.985)');
    $(r,'cup').style.transitionDelay = moving() && p >= 1 ? `${Math.round(DRAW*.7)}ms` : '0ms'; set(r,'cup','fill', p >= 1 ? RED : BONE);
    for (let i = 0; i < 4; i++) set(r,'sr'+i,'opacity', i < TIERS(lv)[0] ? .8 : 0);
    $(r,'lv').textContent = NUM(lv); },
  /* the adaptation is a vortex: it winds back, then spins down into its own eye and blooms back out full size as "Adapted" lands */
  adapt: r => { $(r,'spin').animate([{transform:'rotate(0deg) scale(1)',easing:'cubic-bezier(.4,0,.6,1)'},{transform:'rotate(-30deg) scale(.96)',offset:.1},{transform:'rotate(-30deg) scale(.96)',offset:.14,easing:'cubic-bezier(.5,0,.6,1)'},{transform:'rotate(560deg) scale(.5)',offset:SPUN*.8,easing:'cubic-bezier(.3,0,.2,1)'},{transform:'rotate(720deg) scale(1.16)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'rotate(720deg) scale(1)',offset:SPUN + .1},{transform:'rotate(720deg) scale(1)'}],{duration:ADAPT_MS}); glow(r); },
  /* reborn: it unwinds out of its eye, and the new level's ring is carved */
  reset: (r, st) => { if (!RM){ const e = $(r,'spin'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'rotate(-400deg) scale(.08)',opacity:0},{transform:'rotate(12deg) scale(1.08)',opacity:1,offset:.6},{transform:'rotate(-3deg) scale(.98)',offset:.8},{transform:'none',opacity:1}],{duration:1150,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    ringPop(tierSmall(r, 'sr', st.lv)); } };

/* carballo: the Celtic tree of life as a Galician oak (carballo), in its circle of the world. It starts each level bare, as in winter: roots
   in the soil, a trunk, five limbs and their twigs. The soil feeds it: each stronger session draws the nutrients (the accent, a core line
   and a glowing drop) up from the soil through the roots and trunk, and the next leaves spring open from their buds where they arrive.
   When the crown is in full leaf you have adapted. Each level hangs an acorn on the circle */
const f1 = v => v.toFixed(1);
const qb = (p0, p1, p2, n) => Array.from({ length: n + 1 }, (_, k) => { const t = k/n, u = 1 - t; return [u*u*p0[0] + 2*u*t*p1[0] + t*t*p2[0], u*u*p0[1] + 2*u*t*p1[1] + t*t*p2[1]]; });
const ptsD = pts => 'M' + pts.map(([x, y]) => `${f1(x)} ${f1(y)}`).join('L');
/* a band of varying width round a centreline (w(s) for s from 0 to 1), as one closed outline */
const band = (pts, wf) => { const L = [], R = []; pts.forEach((q, k) => { const a = pts[Math.max(0, k - 1)], b = pts[Math.min(pts.length - 1, k + 1)], dx = b[0] - a[0], dy = b[1] - a[1], n = Math.hypot(dx, dy) || 1, w = wf(k/(pts.length - 1))/2; L.push([q[0] - dy/n*w, q[1] + dx/n*w]); R.unshift([q[0] + dy/n*w, q[1] - dx/n*w]); }); return ptsD(L.concat(R)) + 'Z'; };
const OAK_LEAF = smooth([[0,2],[5,-3],[4,-8],[9,-11],[6,-15],[10,-20],[5,-24],[2,-29],[0,-31],[-2,-29],[-5,-24],[-10,-20],[-6,-15],[-9,-11],[-4,-8],[-5,-3]]);
const OAK_VEINS = 'M0 1 L0 -28 M0 -9 L6 -12 M0 -9 L-6 -12 M0 -17 L7 -20 M0 -17 L-7 -20';
const ACORN = `<path d="M-5 -1 C-6 6 -3 11 0 12 C3 11 6 6 5 -1 Z" fill="#c9b48a"/><path d="M-6.5 0 C-6.5 -5 6.5 -5 6.5 0 Z" fill="#8a7352"/><path d="M0 -4 L1 -8" stroke="#8a7352" stroke-width="1.6" stroke-linecap="round"/>`;
const OAK_LEAF_MARK = 'M0 2 C-3 0 -6 -1 -5 -5 C-8 -6 -8 -10 -4 -11 C-7 -14 -4 -18 -1 -17 C-1 -20 1 -20 1 -17 C4 -18 7 -14 4 -11 C8 -10 8 -6 5 -5 C6 -1 3 0 0 2 Z';
/* oak: each big mark a golden acorn, bigger, hung between its acorns; each great one a glowing red oak leaf on the rim of its crown */
const OAK_TIERS = () => TB(i => atP(124, [168, 192, 144, 216][i], `<g transform="rotate(180) scale(1.4)">${ACORN.split('#c9b48a').join(GILT).split('#8a7352').join(GILT_D)}</g>`),
  i => atP(127, [-22, 22, -44, 44][i], `<path d="${OAK_LEAF_MARK}" transform="scale(1.25)" fill="${BASE_RED}" stroke="#0c0c0e" stroke-width=".8" ${GLOW}/><path d="M0 1 L0 -17" stroke="#0c0c0e" stroke-width=".9" opacity=".45"/>`));
const OAK_ACORNS = [180, 156, 204, 132].map((a, i) => { const [x, y] = pt(124, a); return `<g class="fade" data-k="ac${i}" opacity="0" transform="translate(${x} ${y}) rotate(${a + 180})">${ACORN}</g>`; }).join('');
const dirOf = a => [Math.sin(a*Math.PI/180), -Math.cos(a*Math.PI/180)];
/* soil: the ground line across the circle, below it a faint earth with a few stones */
const OAK_SOIL = 56, OAK_GROUND = (() => { const w = Math.sqrt(124*124 - OAK_SOIL*OAK_SOIL); return `M${f1(-w)} ${OAK_SOIL} Q-50 ${OAK_SOIL - 7} 0 ${OAK_SOIL - 4} Q50 ${OAK_SOIL - 1} ${f1(w)} ${OAK_SOIL}`; })();
const OAK_EARTH = `<path d="${OAK_GROUND} A124 124 0 0 1 ${f1(-Math.sqrt(124*124 - OAK_SOIL*OAK_SOIL))} ${OAK_SOIL}Z" fill="rgba(236,231,220,.055)"/>`
  + [[-70, 78, 3], [-38, 96, 2.4], [-88, 96, 2], [44, 84, 2.8], [78, 72, 2.2], [20, 108, 2], [-12, 76, 1.8], [62, 100, 2.4]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${BONE}" opacity=".3"/>`).join('');
/* the tree is grown, not placed: from the trunk's top four limbs fork twice (each fork in two, shorter and thinner, bending a little), so
   there are sixteen twigs; three leaves sprout at each twig's end, 48 in all, making a rounded crown. Below the ground four roots fork
   once. A fixed seed keeps the same tree every time */
const oakRand = (() => { let x = 11; return () => (x = (x*16807) % 2147483647)/2147483647; })();
const OAK_SEG = [], OAK_TIPS = [], OAK_ROOTS = [];
const oakGrow = (into, x, y, ang, len, w, depth, last, parent, down) => { const d = down ? (a => [Math.sin(a*Math.PI/180), Math.cos(a*Math.PI/180)]) : dirOf, bend = (oakRand() - .5)*16, [dx, dy] = d(ang), [ex, ey] = d(ang + bend),
    end = [x + dx*len*.45 + ex*len*.55, y + dy*len*.45 + ey*len*.55], seg = { pts: qb([x, y], [x + dx*len*.5, y + dy*len*.5], end, 10), w0: w, w1: w*.7, depth, parent, ang: ang + bend };
  into.push(seg); if (depth === last){ if (!down) OAK_TIPS.push(seg); return; }
  [-1, 1].forEach(sd => oakGrow(into, end[0], end[1], ang + bend + sd*(19 + oakRand()*10), len*.76, w*.68, depth + 1, last, seg, down)); };
[[-66, 47], [-26, 48], [26, 48], [66, 47]].forEach(([a, len]) => oakGrow(OAK_SEG, a*.07, 6, a, len, 12.5, 1, 3, null, false));
[[-62, 30], [-22, 34], [22, 34], [62, 30]].forEach(([a, len]) => oakGrow(OAK_ROOTS, a*.16, 50, a, len, 9, 1, 2, null, true));
/* the leaves: three at each twig's end (one along the twig, two to the sides), ordered so the crown fills from the inside out */
const oakAlong = (g, t, side, sc) => { const k = Math.round(t*(g.pts.length - 1)), [x, y] = g.pts[k], [x2, y2] = g.pts[Math.min(g.pts.length - 1, k + 1)], ang = Math.atan2(x2 - x, -(y2 - y))*180/Math.PI;
  return { x, y, a: ang + side*58 + (oakRand() - .5)*12, sc, tip: g, k: 2 }; };
const OAK_BUDS = OAK_TIPS.flatMap(t => { const [x, y] = t.pts[t.pts.length - 1]; return [[0, 1.05], [-46, .88], [46, .88]].map(([da, sc], k) => ({ x, y, a: t.ang + da + (oakRand() - .5)*10, sc, tip: t, k }))
    .concat([oakAlong(t, .45, -1, .8), oakAlong(t, .5, 1, .8)]); })
  .concat(OAK_SEG.filter(g => g.depth === 2).flatMap(g => [oakAlong(g, .55, -1, .85), oakAlong(g, .62, 1, .85)]))
  .sort((p, q) => Math.hypot(p.x, p.y + 20) - Math.hypot(q.x, q.y + 20));
const OAK_N = OAK_BUDS.length;
/* where the nutrients run for leaf j: up through the soil and the trunk, then along each branch from the trunk out to its twig */
const oakChain = seg => seg ? oakChain(seg.parent).concat(seg.pts) : [];
const oakFeed = j => [[0, 112], [0, 50], [0, 6]].concat(oakChain(OAK_BUDS[j].tip));
/* progress: roots 0 to .12, trunk to .2, branches to .3 (limbs, then forks, then twigs), then the leaves spring open one by one */
const OAK_LEAF_AT = j => .3 + .7*(j + 1)/OAK_N;
/* however many leaves a session opens (all 112 when one session makes a whole cycle), they all spring open in this window, from just
   after the nutrients arrive to before the impact, so nothing runs on past "Adapted" */
const OAK_SPROUT_MS = 420;
const OAK_BAND = s => band(s.pts, t => s.w0 + (s.w1 - s.w0)*t);
/* the trunk: one band from below the ground line up into the crown, flaring at its foot; outlined only down its sides, so the roots run
   out from under it and the limbs grow out of it without a seam */
const OAK_TRUNK_PTS = qb([0, 60], [0, 26], [0, -6], 24), oakTrunkW = t => 17 + 22*Math.pow(1 - t, 3.2);
const OAK_TRUNK = band(OAK_TRUNK_PTS, oakTrunkW);
const OAK_TRUNK_SIDES = (() => { const L = [], R = []; OAK_TRUNK_PTS.forEach((q, k) => { const w = oakTrunkW(k/(OAK_TRUNK_PTS.length - 1))/2; L.push([q[0] - w, q[1]]); R.push([q[0] + w, q[1]]); }); return ptsD(L) + ptsD(R); })();
const OAK = { voice:'oak', kick:'Carballo, the Celtic tree of life', name:'Oak', seed:'', sw:'20%', lvInHeart:true,
  desc:'The Celtic tree of life as a Galician oak, bare as in winter at the start of each level. Every stronger session draws nutrients up from the soil through its roots and trunk, and the next leaves spring open where they arrive. When the crown is in full leaf you have adapted; each level hangs an acorn.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle r="150" fill="none"/>${PIV('spin', `<circle r="124" fill="none" stroke="${BONE}" stroke-width="5"/>${OAK_EARTH}<path d="${OAK_GROUND}" fill="none" stroke="${BONE}" stroke-width="2.5" stroke-linecap="round" opacity=".7"/>${OAK_ACORNS}${OAK_TIERS()}
<g data-k="roots" style="transform-box:fill-box;transform-origin:50% 0%">${OAK_ROOTS.map(r => `<path d="${OAK_BAND(r)}" fill="none" stroke="#0c0c0e" stroke-opacity=".6" stroke-width="3"/>`).join('')}${OAK_ROOTS.map(r => `<path d="${OAK_BAND(r)}" fill="${BONE}"/>`).join('')}${OAK_ROOTS.map((r, i) => `<path data-k="rt${i}" d="${ptsD(r.depth === 1 ? r.pts.slice().reverse() : r.pts.slice().reverse())}" fill="none" stroke="${BASE_RED}" stroke-width="${f1(Math.max(1.6, r.w1*.4))}" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`).join('')}</g>
<g data-k="crown" style="transform-box:view-box;transform-origin:0 58px">${OAK_SEG.map(g => `<path d="${OAK_BAND(g)}" fill="none" stroke="#0c0c0e" stroke-opacity=".6" stroke-width="3"/>`).join('')}<path d="${OAK_TRUNK_SIDES}" fill="none" stroke="#0c0c0e" stroke-opacity=".6" stroke-width="3"/><path d="${OAK_TRUNK}" fill="${BONE}"/><path d="${band(OAK_TRUNK_PTS, t => oakTrunkW(t)*.42)}" fill="${SHADE}" transform="translate(${f1(5.5)} 0)"/><path d="M-9 54 C-7 40 -7 26 -6 12 M-3 46 C-2 34 -3 24 -2 12 M3 52 C4 40 3 30 4 18 M-11 30 C-10 22 -10 16 -8 6" fill="none" stroke="${SHADE}" stroke-width="1.6" stroke-linecap="round"/><path data-k="tk" d="M0 58 L0 6" stroke="${BASE_RED}" stroke-width="4.5" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>${OAK_SEG.map(g => `<path d="${OAK_BAND(g)}" fill="${BONE}"/>`).join('')}${OAK_SEG.map(g => `<path d="${OAK_BAND(g)}" fill="${SHADE}" transform="translate(1.6 1.2)" clip-path="none" opacity=".8"/>`).join('')}${OAK_SEG.map(g => `<path d="${OAK_BAND(g)}" fill="${BONE}" transform="translate(-.8 -.6)"/>`).join('')}${OAK_SEG.map((g, i) => `<path data-k="br${i}" d="${ptsD(g.pts)}" fill="none" stroke="${BASE_RED}" stroke-width="${f1(Math.max(1.4, g.w1*.38))}" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`).join('')}
<g data-k="leaves">${OAK_BUDS.map((b, j) => `<g transform="translate(${f1(b.x)} ${f1(b.y)}) rotate(${f1(b.a)})"><g class="sway" style="animation-delay:${(-j*.17).toFixed(2)}s">${b.k ? '' : `<circle r="2.8" fill="${BONE}" stroke="#0c0c0e" stroke-opacity=".5" stroke-width="1"/>`}<g data-k="lf${j}" style="transform:scale(.0001)"><g transform="scale(${(b.sc*.7).toFixed(2)})"><path class="fade" data-k="lc${j}" d="${OAK_LEAF}" fill="${BONE}" stroke="#0c0c0e" stroke-opacity=".55" stroke-width="1.6"/><path d="${OAK_VEINS}" fill="none" stroke="${SHADE}" stroke-width="1.6" stroke-linecap="round"/></g></g></g></g>`).join('')}</g></g>
<path data-k="nu" d="M0 0" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" pathLength="100" stroke-dasharray="1 300" opacity="0" style="filter:drop-shadow(0 0 5px var(--red))"/>`)}</g>${LVTEXT(28)}</svg>`,
  draw(r, st){ const { p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    const f = MODE === 'reset' ? slam : grow;
    /* roots fill from their tips in toward the trunk: the outer forks first, then the main roots */
    OAK_ROOTS.forEach((g, i) => f($(r,'rt'+i),'strokeDashoffset',100*(1 - clamp01((p - (g.depth === 2 ? 0 : .06))/.06)),px));
    f($(r,'tk'),'strokeDashoffset',100*(1 - clamp01((p - .12)/.08)),px);
    OAK_SEG.forEach((g, i) => f($(r,'br'+i),'strokeDashoffset',100*(1 - clamp01((p - .2 - (g.depth - 1)*.034)/.034)),px));
    /* the leaves that open this session spring out of their buds once the nutrients reach them, one after another */
    let fresh = [];
    for (let j = 0; j < OAK_N; j++){ const on = p >= OAK_LEAF_AT(j) - 1e-6, g = $(r,'lf'+j), was = g._on; g._on = on; $(r,'lc'+j).setAttribute('fill', on ? RED : BONE);
      g.getAnimations().forEach(a => a.cancel()); g.style.transform = on ? 'none' : 'scale(.0001)';
      if (was === undefined || was === on || RM || MODE === 'set') continue;
      if (on && moving()) fresh.push(j);
      else if (on) g.animate([{transform:'scale(.0001)'},{transform:'none'}],{duration:500,easing:'cubic-bezier(.3,1.5,.5,1)',fill:'backwards'});
      else g.animate([{transform:'none'},{transform:'scale(.0001)'}],{duration: MODE === 'reset' ? DRAIN : 450,easing:'cubic-bezier(.5,0,.8,.4)',fill:'backwards'}); }
    const gap = Math.min(90, OAK_SPROUT_MS/Math.max(1, fresh.length));
    fresh.forEach((j, n) => $(r,'lf'+j).animate([{transform:'scale(.0001)'},{transform:'scale(1.3)',offset:.55},{transform:'scale(.9)',offset:.8},{transform:'none'}],{duration:Math.min(520, 300 + gap*4),delay:Math.round(DRAW*.85 + n*gap),easing:'cubic-bezier(.3,.7,.4,1)',fill:'backwards'}));
    /* a glowing drop of nutrients runs up from the soil to the first new leaf (or to the sap's front) through the wind-up */
    if (moving() && MODE === 'turn'){ const nu = $(r,'nu'), to = fresh.length ? fresh[0] : null, pts = to !== null ? oakFeed(to) : [[0, 112], [0, 46], [0, -10]].slice(0, p < .12 ? 1 : p < .2 ? 2 : 3).concat([[0, 112 - 122*clamp01(p/.2)]]);
      nu.setAttribute('d', ptsD(pts)); nu.animate([{opacity:0, strokeDashoffset:'0px'},{opacity:1, offset:.08},{opacity:1, strokeDashoffset:'-98px', offset:.92},{opacity:0, strokeDashoffset:'-99px'}],{duration:Math.round(DRAW*.95), easing:'cubic-bezier(.4,0,.6,1)'}); }
    /* a turn: the crown bends back into the wind-up and sways through on the impact; the roots grip */
    beat($(r,'crown'), 'rotate(-4.5deg)', 'rotate(3.5deg)', 'rotate(-1.2deg)'); beat($(r,'roots'), 'scale(1.05,.93)', 'scale(.98,1.04)', 'scale(1.01,.99)');
    for (let i = 0; i < 4; i++) set(r,'ac'+i,'opacity', i < TIERS(lv)[0] ? 1 : 0);
    $(r,'lv').textContent = NUM(lv); },
  /* the adaptation: the tree shakes as the strength runs through it, then swells, its crown lifting, as "Adapted" lands */
  adapt: r => { $(r,'spin').animate([{transform:'scale(1)'},{transform:'scale(.95)',offset:.1},{transform:'scale(.95)',offset:.14,easing:'cubic-bezier(.4,0,.2,1)'},{transform:'scale(1.13)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'scale(1)',offset:SPUN + .12},{transform:'scale(1)'}],{duration:ADAPT_MS});
    $(r,'crown').animate([0,-3,3,-3.5,3.5,-4,4,-3,2.5,-1.5,0].map((d, i, l) => ({ transform:`rotate(${d}deg)`, offset: i/(l.length - 1)*SPUN })).concat([{transform:'rotate(0deg)'}]),{duration:ADAPT_MS}); glow(r); },
  /* reborn: the tree grows back up out of its roots, and the new level's acorn drops onto the circle */
  reset: (r, st) => { if (!RM){ const e = $(r,'spin'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'scale(.12)',opacity:0},{transform:'scale(1.07)',opacity:1,offset:.6},{transform:'scale(.98)',offset:.8},{transform:'none',opacity:1}],{duration:1150,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    const ac = tierSmall(r, 'ac', st.lv); if (ac && !RM) ac.animate([{opacity:0},{opacity:1}],{duration:700,delay:300,fill:'backwards',easing:'ease-out'}); } };
OPTIONS.push(SPIRAL, OAK);
/* Mogor labyrinth: after the labyrinths carved on the rocks of Mogor (Marín). Stylised, not a tracing of the carving: carved grooves for walls, four circuits; the walk enters at
   the bottom, runs the long way round each circuit and turns inward, circuit after circuit, to the centre. The walk fills with progress and a
   light marks the walker; reaching the centre is the adaptation. Each level carves a cup-and-ring mark beside it */
const MZ_W = [114, 94, 74, 54, 34], MZ_GAP = [180, 160, 200, 160, 200], MZ_RAD = [[170, 94, 114], [180, 74, 94], [180, 54, 74], [180, 34, 54]];
const P2 = (r, a) => pt(r, a).join(' ');
const mzWall = (r, g) => `M${P2(r, g + 8)} A${r} ${r} 0 1 1 ${P2(r, g - 8)}`;
const MZ_WALK = `M${P2(134, 180)} L${P2(104, 180)} A104 104 0 1 1 ${P2(104, 160)} L${P2(84, 160)} A84 84 0 1 0 ${P2(84, 200)} L${P2(64, 200)} A64 64 0 1 1 ${P2(64, 160)} L${P2(44, 160)} A44 44 0 1 0 ${P2(44, 200)} L${P2(20, 200)}`;
/* level marks: a different Galician rock-art symbol carved beside it for each level: a cup-and-ring with its groove, a spiral, a triple
   cup-and-ring, a sun (a cup with rays) and a pair of cups joined by a groove */
const MZ_SYM = [
  `<circle r="8.5" fill="none" stroke="${BONE}" stroke-width="2.2"/><circle r="3.6" fill="${BONE}"/><path d="M0 8.5 L0 15" stroke="${BONE}" stroke-width="2.2" stroke-linecap="round"/>`,
  `<path d="${'M' + Array.from({ length: 49 }, (_, k) => { const th = k/48*2.3*2*Math.PI, rr = 1 + 8.5*k/48; return `${(rr*Math.cos(th)).toFixed(1)} ${(rr*Math.sin(th)).toFixed(1)}`; }).join('L')}" fill="none" stroke="${BONE}" stroke-width="2.2" stroke-linecap="round"/>`,
  `<circle r="11" fill="none" stroke="${BONE}" stroke-width="1.8"/><circle r="7" fill="none" stroke="${BONE}" stroke-width="1.8"/><circle r="3" fill="${BONE}"/>`,
  `<circle r="4.5" fill="${BONE}"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => { const [x1, y1] = pt(7.5, a), [x2, y2] = pt(12, a); return `<path d="M${x1} ${y1} L${x2} ${y2}" stroke="${BONE}" stroke-width="2" stroke-linecap="round"/>`; }).join('')}`,
  `<circle cx="-7" r="4" fill="${BONE}"/><circle cx="7" r="4" fill="${BONE}"/><path d="M-3 0 L3 0" stroke="${BONE}" stroke-width="2"/><circle cx="-7" r="7.5" fill="none" stroke="${BONE}" stroke-width="1.6"/>`,
];
const MZ_CUPS = [215, 145, 250, 110].map((a, i) => { const [x, y] = pt(136, a); return `<g transform="translate(${x} ${y})"><g class="fade" data-k="cm${i}" opacity="0">${MZ_SYM[i]}</g></g>`; }).join('');
const mzRipple = (r, delay) => { [0, 1, 2].forEach(i => $(r,'rp'+i).animate([{transform:'scale(1)',opacity:.95},{transform:'scale(6.2)',opacity:0}],{duration:1100,delay:delay + i*170,easing:'cubic-bezier(.2,.6,.4,1)'}));
  MZ_W.map((_, i) => MZ_W.length - 1 - i).forEach((i, n) => $(r,'w'+i).animate([{filter:'none'},{filter:'drop-shadow(0 0 5px var(--red)) brightness(1.3)',offset:.3},{filter:'none'}],{duration:520,delay:delay + 80 + n*110})); };
const MAZE = { voice:'maze', kick:'Mogor labyrinth, Galician rock art', name:'Labyrinth', seed:'', sw:'20%', lvInHeart:true,
  desc:'A labyrinth after the ones carved on the rocks of Mogor. Every stronger session walks you further along its path, round each circuit and inward. When you reach the centre you have adapted; each level carves a cup-and-ring mark beside it.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle r="150" fill="none"/>${MZ_CUPS}${MZ_TIERS()}${PIV('spin', `<circle r="124" fill="rgba(236,231,220,.035)"/>
<path d="${MZ_WALK}" fill="none" stroke="${BONE}" stroke-width="1.4" stroke-dasharray="1 6" stroke-linecap="round" opacity=".45"/>
<path data-k="walk" d="${MZ_WALK}" fill="none" stroke="${BASE_RED}" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity=".9" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>
${MZ_W.map((r, i) => PIV('w' + i, `<path d="${mzWall(r, MZ_GAP[i])}" fill="none" stroke="${BONE}" stroke-width="7.5" stroke-linecap="round"/><path d="${mzWall(r, MZ_GAP[i])}" fill="none" stroke="${SHADE}" stroke-width="2.2" stroke-linecap="round"/>${MZ_RAD.filter(([, lo]) => lo === r).map(([a, lo, hi]) => `<path d="M${P2(lo, a)} L${P2(hi, a)}" stroke="${BONE}" stroke-width="7.5" stroke-linecap="round"/>`).join('')}`)).join('')}
<circle r="21" fill="${INK}" stroke="${BONE}" stroke-width="2.5"/><circle class="fade eyeglow" data-k="core" r="13" fill="none" stroke="${BONE}" stroke-width="1.6" opacity=".5"/>
<circle class="fade" data-k="ember" r="19" fill="${BASE_RED}" opacity="0" style="filter:drop-shadow(0 0 8px var(--red))"/>${[0, 1, 2].map(i => `<circle data-k="rp${i}" r="20" fill="none" stroke="${BASE_RED}" stroke-width="3" opacity="0" style="transform-box:view-box;transform-origin:0 0"/>`).join('')}
<path data-k="wk" d="${MZ_WALK}" fill="none" stroke="#fff" stroke-width="9" stroke-linecap="round" pathLength="100" stroke-dasharray="1.5 300" stroke-dashoffset="1.5" opacity="0" style="filter:drop-shadow(0 0 6px var(--red))"/>`)}</g>${LVTEXT()}</svg>`,
  draw(r, st){ const { p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    const wk = $(r,'wk'), was = wk._v, f = MODE === 'reset' ? slam : grow;
    f($(r,'walk'),'strokeDashoffset',100*(1-p),px); f(wk,'strokeDashoffset',1.5-100*p,px); spark(wk, was);
    /* a turn: the carved stone gathers (the rings tighten) and the walk lands on the impact */
    beat($(r,'spin'), 'scale(.93)', 'scale(1.045)', 'scale(.99)');
    /* reaching the centre: the cup-and-ring at its heart catches fire, and rings of light ripple out through the walls, inner wall first */
    const lit = p >= 1, wasLit = r._mzLit; r._mzLit = lit; const at = moving() && lit ? Math.round(DRAW*.75) : 0;
    for (const k of ['core', 'ember', 'lv']) $(r,k).style.transitionDelay = `${at}ms`;
    set(r,'core','stroke', lit ? RED : BONE); set(r,'core','opacity', lit ? 1 : .5); set(r,'ember','opacity', lit ? 1 : 0); set(r,'lv','fill', lit ? INK : RED);
    if (lit && wasLit === false && MODE === 'turn' && !RM) mzRipple(r, at);
    for (let i = 0; i < 4; i++) set(r,'cm'+i,'opacity', i < TIERS(lv)[0] ? .85 : 0);
    $(r,'lv').textContent = NUM(lv); },
  /* the adaptation: its rings turn like a combination lock, each the other way from its neighbour and the inner ones faster, and lock back
     into line as "Adapted" lands */
  adapt: r => { MZ_W.forEach((_, i) => { const d = (i % 2 ? -1 : 1)*360*(i + 1)/2; $(r,'w'+i).animate([{transform:'rotate(0deg)'},{transform:`rotate(${-d*.05}deg)`,offset:.12,easing:'cubic-bezier(.45,0,.3,1)'},{transform:`rotate(${d}deg)`,offset:SPUN,easing:'cubic-bezier(.2,.7,.3,1)'},{transform:`rotate(${d}deg)`}],{duration:ADAPT_MS}); });
    $(r,'walk').animate([{opacity:.9},{opacity:.35,offset:.15},{opacity:.35,offset:SPUN*.9},{opacity:1,offset:SPUN},{opacity:.9}],{duration:ADAPT_MS});
    /* as the lock clicks into line the heart flares and the light ripples out again */
    $(r,'ember').animate([{transform:'scale(1)'},{transform:'scale(.7)',offset:.5},{transform:'scale(1.5)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'scale(1)',offset:Math.min(.99, SPUN + .12)},{transform:'scale(1)'}],{duration:ADAPT_MS}); if (!RM) mzRipple(r, Math.round(ADAPT_MS*SPUN) - 60); glow(r); },
  reset: (r, st) => { if (!RM){ const e = $(r,'spin'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'scale(.1)',opacity:0},{transform:'scale(1.06)',opacity:1,offset:.6},{transform:'scale(.98)',offset:.8},{transform:'none',opacity:1}],{duration:1150,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    ringPop(tierSmall(r, 'cm', st.lv)); } };

/* Ourense torc: the Iron Age gold neck ring of the castro culture. A rigid, open C with a heavy pear-shaped terminal on each side, its band
   bordered by two engraved lines. Its progress is an inscription: glyphs of an invented script (no script is known on castro torcs, so
   none is imitated) write themselves in the accent, stroke by stroke, from the closed top down both sides toward the terminals. When both
   sides are written it closes: the ends glide round the circle, so it stays perfectly round, and the terminals stop just short of touching;
   the inscription lights up and a light runs round the ring as it rolls once. Each level sets a gold stud above it */
const GOLD = '#d6bf7e', TQ = 96, TQ_END = 154, TQ_FULL = 178, TQ_CLOSE = 3.6;
const tqArc = (r, a, b, sweep) => `M${P2(r, a)} A${r} ${r} 0 ${Math.abs(b - a) > 180 ? 1 : 0} ${sweep} ${P2(r, b)}`;
/* eight invented glyphs, each a few pen strokes in a 8 x 12 box */
const TQ_GLYPHS = ['M0 -6L0 6M0 -1L4 -5', 'M-3 -6L0 6L3 -6', 'M0 -6L0 6M-3 -2L3 2', 'M-3 -5Q0 -8 3 -5Q3 -1 0 -1L0 6', 'M-3 6L-3 -6L3 6L3 -6', 'M0 6L0 -6L4 -3L0 0', 'M-3 -4Q0 -8 3 -4Q0 0 -3 4Q0 8 3 4', 'M-3 -6L-3 6M3 -6L3 6M-3 0L3 0'];
const TQ_NG = 17, TQ_SEQ = [3, 0, 6, 1, 4, 2, 7, 5, 0, 3, 1, 6, 2, 5, 7, 4, 1];
const tqGlyphAt = (s, k) => { const a = s > 0 ? 41 + k*(TQ_END - 47)/(TQ_NG - 1) : 360 - 41 - k*(TQ_END - 47)/(TQ_NG - 1), [x, y] = pt(TQ, a); return `translate(${x} ${y}) rotate(${a + (s > 0 ? 90 : -90)})`; };
const TQ_TK = (() => { const arm = 'M' + Array.from({ length: 41 }, (_, k) => { const s = k/40, th = Math.PI + s*1.15*2*Math.PI, rr = 50 - 44*Math.pow(s, .7); return `${((50 + rr*Math.cos(th))*.082).toFixed(2)} ${(rr*Math.sin(th)*.082).toFixed(2)}`; }).join('L');
  return k => `<g class="fade" data-k="${k}" transform="translate(0 6)" fill="none" stroke="#5a4a24" stroke-opacity=".8" stroke-width="1.7" stroke-linecap="round">${[0, 90, 180, 270].map(a => `<path d="${arm}" transform="rotate(${a})"/>`).join('')}</g>`; })();
const tqKnob = (k, a) => { const [x, y] = pt(TQ, a); return `<g transform="translate(${x} ${y}) rotate(${a + (a < 180 ? -90 : 90)})"><path class="fade" data-k="${k}" d="M0 -10 C9 -10 15 -2 15 7 C15 17 8 22 0 22 C-8 22 -15 17 -15 7 C-15 -2 -9 -10 0 -10 Z" fill="${GOLD}" stroke="#0c0c0e" stroke-opacity=".4" stroke-width="1.5"/><path d="M6 -7 C12 -3 14 4 13 10 C12 16 8 20 3 21 C9 15 10 4 6 -7 Z" fill="${SHADE}"/><path d="M-10 -11 L10 -11" stroke="#5a4a24" stroke-opacity=".6" stroke-width="3" stroke-linecap="round"/>${TQ_TK(k === 'kr' ? 'ker' : 'kel')}</g>`; };
/* one side of the band, drawn the whole way round to the bottom (178°) and shown only as far as its end, so closing just shows more of it */
const tqSide = s => { const sw = s > 0 ? 1 : 0, from = s > 0 ? 0 : 360, to = s > 0 ? TQ_FULL : 360 - TQ_FULL, lim = (TQ_END/TQ_FULL*100).toFixed(2), sd = s > 0 ? 'r' : 'l';
  return `<g data-k="qb${sd}" style="stroke-dasharray:${lim} 200"><path d="${tqArc(TQ, from, to, sw)}" fill="none" stroke="${GOLD}" stroke-width="20" pathLength="100" style="stroke-dasharray:inherit"/>${[TQ - 7.5, TQ + 7.5].map(r => `<path d="${tqArc(r, from, to, sw)}" fill="none" stroke="#5a4a24" stroke-opacity=".55" stroke-width="1.3" pathLength="100" style="stroke-dasharray:inherit"/>`).join('')}</g>
<g data-k="ins${sd}">${Array.from({ length: TQ_NG }, (_, k) => { const g = TQ_GLYPHS[TQ_SEQ[k]]; return `<g transform="${tqGlyphAt(s, k)}"><path d="${g}" fill="none" stroke="#5a4a24" stroke-opacity=".28" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path data-k="g${sd}${k}" d="${g}" fill="none" stroke="${BASE_RED}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" pathLength="1" stroke-dasharray="1 2" stroke-dashoffset="1"/></g>`; }).join('')}</g>
<g class="tqk" data-k="kg${sd}">${tqKnob(s > 0 ? 'kr' : 'kl', s > 0 ? 160 : 200)}</g>`; };
/* level marks: gold beads threaded on the band at its top, one for the first level, then a pair either side for each next one */
/* level marks: one gold bead threaded on the band per level, up to four; at the fifth they merge into one big bead with an engraved ring
   (5.4b), the big ones in the middle and the small ones either side. Each bead's place is set as it is drawn */
const TQ_SB = 7.5, TQ_BB = 11;
const tqBead = (big) => `<g transform="translate(0 ${-TQ})"><ellipse rx="${big ? 7.6 : 5.4}" ry="${big ? 15.5 : 13}" fill="${GOLD}" stroke="#0c0c0e" stroke-opacity=".5" stroke-width="1.3"/><ellipse rx="${big ? 3.2 : 2.3}" ry="${big ? 12.5 : 10.5}" fill="${SHADE}" transform="translate(2 1)"/>${big ? `<circle r="4.2" fill="none" stroke="#5a4a24" stroke-opacity=".7" stroke-width="1.4"/>` : `<path d="M-5.4 0 L5.4 0" stroke="#5a4a24" stroke-opacity=".45" stroke-width="1.1"/>`}</g>`;
const tqGreat = () => `<g transform="translate(0 ${-TQ})"><ellipse rx="9" ry="17.5" fill="${GOLD}" stroke="#0c0c0e" stroke-opacity=".5" stroke-width="1.3"/><ellipse rx="3.6" ry="14" fill="${SHADE}" transform="translate(2.4 1)"/><circle r="5" fill="none" stroke="${BASE_RED}" stroke-width="1.8" ${GLOW}/><circle r="1.6" fill="${BASE_RED}"/></g>`;
const TQ_STUDS = [0, 1, 2, 3].map(i => `<g data-k="qpg${i}"><g class="fade" data-k="tg${i}" opacity="0">${tqGreat()}</g></g>`).join('') + [0, 1, 2, 3].map(i => `<g data-k="qpb${i}"><g class="fade" data-k="qb${i}" opacity="0">${tqBead(true)}</g></g>`).join('') + [0, 1, 2, 3].map(i => `<g data-k="qps${i}"><g class="fade" data-k="tr${i}" opacity="0">${tqBead(false)}</g></g>`).join('');
/* lays the beads out round the top: the big ones in the middle, the small ones added alternately right and left */
const TQ_GB = 13;
const tqBeads = (r, lv) => { const [sm, bg, gr0] = TIERS(lv), gr = Math.min(gr0, 4);
  /* small bead i: even i go right, odd left, in order of arrival */
  const order = []; for (let i = 0; i < sm; i++) order.push(i); const L = order.filter(i => i % 2), R = order.filter(i => i % 2 === 0);
  /* the great beads sit in the middle, the big ones either side of them, the small ones outside */
  const half = (k, n, w, odd) => Array.from({ length: n }, (_, i) => i).filter(i => i % 2 === odd).map(i => [k, i, w]);
  const seq = L.reverse().map(i => ['qps', i, TQ_SB]).concat(half('qpb', bg, TQ_BB, 1).reverse(), Array.from({ length: gr }, (_, i) => ['qpg', i, TQ_GB]), half('qpb', bg, TQ_BB, 0), R.map(i => ['qps', i, TQ_SB]));
  let a = -seq.reduce((t, x) => t + x[2], 0)/2; seq.forEach(([k, i, w]) => { a += w/2; set(r, k + i, 'transform', `rotate(${a.toFixed(2)})`); a += w/2; });
  for (let i = 0; i < 4; i++){ set(r,'tr'+i,'opacity', i < sm ? 1 : 0); set(r,'qb'+i,'opacity', i < bg ? 1 : 0); set(r,'tg'+i,'opacity', i < gr ? 1 : 0); } };
const TORC = { voice:'torc', kick:'Ourense torc, castro gold', name:'Torc', seed:'', sw:'20%', lvInHeart:true,
  desc:'The gold neck ring of the castro culture, a rigid open C with heavy terminals, like the torcs found near Ourense. Every stronger session writes more of an inscription along it, from its closed top down both sides. When both sides are written you have adapted: it closes into a perfect circle and rolls once; each level sets a gold stud above it.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle r="150" fill="none"/>${PIV('spin', PIV('twist', `${tqSide(1)}${tqSide(-1)}${TQ_STUDS}<path class="tglint" d="${tqArc(TQ + 4, 320, 360, 1)}" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" opacity=".3"/>
<circle data-k="run" r="${TQ}" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round" pathLength="100" stroke-dasharray="4 200" opacity="0" transform="rotate(-90)" style="filter:drop-shadow(0 0 6px var(--red))"/>`))}</g>${LVTEXT()}</svg>`,
  draw(r, st){ const { p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    /* the inscription: as many glyphs written on each side as the progress reaches; new ones are written stroke by stroke through the wind-up */
    const n = Math.round(p*TQ_NG), slip = MODE === 'slip';
    for (const sd of ['r', 'l']){ let fresh = 0;
      for (let k = 0; k < TQ_NG; k++){ const g = $(r,'g' + sd + k), on = k < n, was = g._on; g._on = on; g.getAnimations().forEach(a => a.cancel()); g.style.strokeDashoffset = on ? '0' : '1';
        if (was === undefined || was === on || RM || MODE === 'set') continue;
        if (on && moving()){ g.animate([{strokeDashoffset:'1'},{strokeDashoffset:'0'}],{duration:Math.round(DRAW*.3), delay:Math.round(DRAW*.1) + fresh*Math.round(DRAW*.55/Math.max(1, Math.ceil(TQ_NG/N))), easing:'ease-out', fill:'backwards'}); fresh++; }
        else g.animate([{strokeDashoffset: on ? '1' : '0'},{strokeDashoffset: on ? '0' : '1'}],{duration: MODE === 'reset' ? DRAIN : slip ? 500 : 400, delay: on ? 0 : (TQ_NG - k)*12, easing:'ease-in-out', fill:'backwards'}); } }
    /* a turn: the heavy ring swings back from its top, swings through on the impact and settles, as if worn */
    beat($(r,'twist'), 'rotate(-7deg)', 'rotate(4.5deg)', 'rotate(-1.2deg)');
    /* when both sides are written, the tetraskeles engraved on the terminals take the accent (the gold itself never does) */
    for (const k of ['ker','kel']){ $(r,k).style.transitionDelay = moving() && p >= 1 ? `${Math.round(DRAW*.7)}ms` : '0ms'; set(r,k,'stroke', p >= 1 ? RED : '#5a4a24'); set(r,k,'stroke-opacity', p >= 1 ? 1 : .8); }
    tqBeads(r, lv);
    $(r,'lv').textContent = NUM(lv); },
  /* the adaptation: the ends open a hair, then glide round the circle until the terminals almost meet (it stays a perfect circle); the
     inscription lights up, a light runs twice round the ring as it rolls once, and it swells as "Adapted" lands. It stays closed until the
     level's rebirth reopens it */
  adapt: r => { const lim = TQ_END/TQ_FULL*100, shut = (TQ_END + TQ_CLOSE)/TQ_FULL*100, A = { duration:ADAPT_MS, fill:'forwards' };
    for (const [sd, sg] of [['r', 1], ['l', -1]]){
      $(r,'qb' + sd).animate([{strokeDasharray:`${lim} 200`},{strokeDasharray:`${lim - 1.2} 200`,offset:.1},{strokeDasharray:`${shut} 200`,offset:.28,easing:'cubic-bezier(.5,0,.2,1)'},{strokeDasharray:`${shut} 200`}],A);
      $(r,'kg' + sd).animate([{transform:'rotate(0deg)'},{transform:`rotate(${-1.4*sg}deg)`,offset:.1},{transform:`rotate(${TQ_CLOSE*sg}deg)`,offset:.28,easing:'cubic-bezier(.5,0,.2,1)'},{transform:`rotate(${TQ_CLOSE*sg}deg)`}],A);
      $(r,'ins' + sd).animate([{filter:'none'},{filter:'none',offset:.26},{filter:'brightness(1.5) drop-shadow(0 0 3px var(--red))',offset:.34},{filter:'brightness(1.3) drop-shadow(0 0 2px var(--red))',offset:SPUN},{filter:'none',offset:Math.min(.98, SPUN + .2)},{filter:'none'}],{duration:ADAPT_MS}); }
    $(r,'run').animate([{opacity:0,strokeDashoffset:'0'},{opacity:0,strokeDashoffset:'0',offset:.3},{opacity:1,offset:.33},{opacity:1,strokeDashoffset:'-200',offset:SPUN - .02},{opacity:0,strokeDashoffset:'-204',offset:SPUN + .04},{opacity:0}],{duration:ADAPT_MS,easing:'cubic-bezier(.4,0,.6,1)'});
    $(r,'spin').animate([{transform:'rotate(0deg) scale(1)'},{transform:'rotate(0deg) scale(.97)',offset:.28,easing:'cubic-bezier(.45,0,.25,1)'},{transform:'rotate(360deg) scale(1.1)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'rotate(360deg) scale(1)',offset:SPUN + .1},{transform:'rotate(360deg) scale(1)'}],{duration:ADAPT_MS}); glow(r); },
  /* reborn: the closed ring opens back into its C as it turns in, growing from small, and the new level's stud is set */
  reset: (r, st) => { const lim = TQ_END/TQ_FULL*100, shut = (TQ_END + TQ_CLOSE)/TQ_FULL*100;
    for (const [sd, sg] of [['r', 1], ['l', -1]]){ const b = $(r,'qb' + sd), k = $(r,'kg' + sd); b.getAnimations().forEach(a => a.cancel()); k.getAnimations().forEach(a => a.cancel());
      if (!RM){ b.animate([{strokeDasharray:`${shut} 200`},{strokeDasharray:`${shut} 200`,offset:.4},{strokeDasharray:`${lim} 200`}],{duration:1150,easing:'cubic-bezier(.3,.6,.3,1)'}); k.animate([{transform:`rotate(${TQ_CLOSE*sg}deg)`},{transform:`rotate(${TQ_CLOSE*sg}deg)`,offset:.4},{transform:'rotate(0deg)'}],{duration:1150,easing:'cubic-bezier(.3,.6,.3,1)'}); } }
    if (!RM){ const e = $(r,'spin'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'rotate(-90deg) scale(.2)',opacity:0},{transform:'rotate(8deg) scale(1.06)',opacity:1,offset:.6},{transform:'rotate(-2deg) scale(.99)',offset:.8},{transform:'none',opacity:1}],{duration:1150,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    { const [sm, bg] = TIERS(st.lv); ringPop(sm ? $(r,'tr'+(sm - 1)) : bg ? $(r,'qb'+(bg - 1)) : null); } } };

/* hexapetal rosette: the six-petal rosette in a circle, carved in openwork on castro stones (Castromao) and on torc terminals; drawn with a
   compass, each petal is the lens between the centre and a point of the circle. The petals fill from the centre, one after another;
   all six bloom at the adaptation, when it turns like a sun wheel. Each level adds a ring of dots */
const RO = 100, PETAL = a => { const [x, y] = pt(RO, a); return `M0 0 A${RO} ${RO} 0 0 1 ${x} ${y} A${RO} ${RO} 0 0 1 0 0Z`; };
/* carving: a rim of triangles (36 teeth), the compass construction's six outer lenses cut as fine lines, a boss in each, and an inset line
   and a groove in each raised petal */
const RO_SAW = (() => { let d = ''; for (let k = 0; k < 36; k++){ const a0 = k*10, a1 = a0 + 5, a2 = a0 + 10; d += `M${P2(110, a0)} L${P2(123, a1)} L${P2(110, a2)}Z`; } return d; })();
const RO_LENS = [30, 90, 150, 210, 270, 330].map(a => `M${P2(RO, a - 30)} A${RO} ${RO} 0 0 0 ${P2(RO, a + 30)} A${RO} ${RO} 0 0 0 ${P2(RO, a - 30)}Z`).join('');
const RO_BOSS = [30, 90, 150, 210, 270, 330].map(a => { const [x, y] = pt(RO*.8, a); return `<circle cx="${x}" cy="${y}" r="4.2" fill="${BONE}"/>`; }).join('');
const RO_DOTS = [130, 136, 142, 148].map((r, i) => `<circle class="fade" data-k="rd${i}" r="${r}" fill="none" stroke="${BONE}" stroke-width="${3.2 - i*.4}" stroke-linecap="round" stroke-dasharray="0 ${10 + i*2}" opacity="0"/>`).join('');
const ROSE = { voice:'rose', kick:'Hexapetal rosette, castro stone', name:'Rosette', seed:'', sw:'20%', lvInHeart:true,
  desc:'The six-petal rosette carved on castro stones and torc terminals, drawn with a compass. Every stronger session fills the next petal out from the centre. When all six bloom you have adapted and it turns like a sun wheel; each level adds a ring of dots.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle r="150" fill="none"/>${RO_DOTS}${RO_TIERS()}${PIV('spin', `<circle r="124" fill="rgba(236,231,220,.04)" stroke="${BONE}" stroke-width="2.5" opacity=".8"/><path d="${RO_SAW}" fill="${BONE}" opacity=".85"/><circle r="${RO + 7}" fill="none" stroke="${BONE}" stroke-width="5"/>
<path d="${RO_LENS}" fill="none" stroke="${BONE}" stroke-width="2.2" opacity=".55"/>${RO_BOSS}
${PIV('bloom', PIV('petals', [0, 60, 120, 180, 240, 300].map((a, i) => { const [gx, gy] = pt(RO*.8, a); return `<path d="${PETAL(a)}" fill="${BONE}" stroke="#0c0c0e" stroke-opacity=".45" stroke-width="1.6"/><path class="flick" data-k="pf${i}" d="${PETAL(a)}" fill="${BASE_RED}" style="transform:scale(0)"/><path d="${PETAL(a)}" fill="none" stroke="${SHADE}" stroke-width="2" transform="scale(.74)"/><path d="M0 0 L${gx} ${gy}" stroke="${SHADE}" stroke-width="3.2" stroke-linecap="round"/>`; }).join(''), ' sunopen'))}`)}</g>${LVTEXT().replace('<text ', '<text stroke="#0c0c0e" stroke-width="7" stroke-linejoin="round" paint-order="stroke" ')}</svg>`,
  draw(r, st){ const { p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    const f = MODE === 'reset' ? slam : grow;
    for (let i = 0; i < 6; i++) f($(r,'pf'+i),'transform', clamp01(p*6 - i), v => `scale(${v.toFixed(3)})`);
    /* a turn: it closes a little, turning back, and opens past full on the impact, like a flower to the sun */
    beat($(r,'bloom'), 'rotate(-12deg) scale(.9)', 'rotate(5deg) scale(1.06)', 'rotate(-1.5deg) scale(.99)');
    for (let i = 0; i < 4; i++) set(r,'rd'+i,'opacity', i < TIERS(lv)[0] ? .8 : 0);
    $(r,'lv').textContent = NUM(lv); },
  adapt: r => { $(r,'spin').animate([{transform:'rotate(0deg) scale(1)',easing:'cubic-bezier(.4,0,.6,1)'},{transform:'rotate(-24deg) scale(.95)',offset:.1},{transform:'rotate(-24deg) scale(.95)',offset:.14,easing:'cubic-bezier(.45,0,.3,1)'},{transform:'rotate(720deg) scale(1.12)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'rotate(720deg) scale(1)',offset:SPUN + .1},{transform:'rotate(720deg) scale(1)'}],{duration:ADAPT_MS});
    $(r,'bloom').animate([{transform:'scale(1)'},{transform:'scale(.8)',offset:.3},{transform:'scale(1.15)',offset:SPUN,easing:'cubic-bezier(.3,.6,.4,1)'},{transform:'scale(1)',offset:SPUN + .12},{transform:'scale(1)'}],{duration:ADAPT_MS}); glow(r); },
  reset: (r, st) => { if (!RM){ const e = $(r,'bloom'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'rotate(-120deg) scale(.05)',opacity:0},{transform:'rotate(8deg) scale(1.08)',opacity:1,offset:.6},{transform:'none',opacity:1}],{duration:1100,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    ringPop(tierSmall(r, 'rd', st.lv)); } };

/* tetraskele: the four-armed sister of the triskele, beside it on castro stones. Four rounded spiral arms (never hooked, which would read
   as a swastika), each curling round its own eye. The fire runs out along the arms one after another; it turns a quarter for a whole
   cycle, ratcheting, and its adaptation is a spin in quarter steps. Each level adds a ring of four dots */
/* the arms' curls close faster than an even spiral (radius ~ 1 - s^.7), so each arm's outer sweep just touches its neighbour and never
   crosses it: measured, the closest approach of two neighbouring centrelines is 17.6, the band's width. The old arms crossed by 9 px, so one
   arm looked laid over the next. The figure is drawn in passes (one outline under everything, then the bone, then the fire) so the four
   arms and the middle read as one carved shape with one edge */
const TK_C = 50, TK_TURNS = 1.3, TK_END = 6, TK_K = .7, TK_S = 1.42, TK_W = 17;
const TK_ARM = 'M' + Array.from({ length: 241 }, (_, k) => { const s = k/240, th = Math.PI + s*TK_TURNS*2*Math.PI, rr = TK_C - (TK_C - TK_END)*Math.pow(s, TK_K); return `${((TK_C + rr*Math.cos(th))*TK_S).toFixed(2)} ${(rr*Math.sin(th)*TK_S).toFixed(2)}`; }).join('L');
/* tetraskele: a gilded boss set in the eye of an arm (they turn with it); a great one a glowing red stone in the boss */
const TK_TIERS = () => TB(i => `<g transform="rotate(${90*i}) translate(${(TK_C*TK_S).toFixed(1)} 0)"><circle r="9" fill="#0c0c0e" opacity=".5"/><circle r="7.4" fill="${GILT}" stroke="${GILT_D}" stroke-width="1.2"/><circle r="3.2" fill="none" stroke="${GILT_D}" stroke-width="1.1"/></g>`,
  i => `<g transform="rotate(${90*i}) translate(${(TK_C*TK_S).toFixed(1)} 0)"><circle r="5.4" fill="#0c0c0e"/><circle r="4.4" fill="${BASE_RED}" stroke="${GILT}" stroke-width="1.4" ${GLOW}/></g>`);
const TK_PASS = (fn) => [0, 90, 180, 270].map((a, i) => `<g transform="rotate(${a})">${fn(i)}</g>`).join('');
/* level marks, carved round it like the motifs beside a tetraskele on a castro stone: four small spirals on the diagonals, then four small
   triskeles between them, then a trio of dots outside each spiral */
const tkCurl = `<path d="${'M' + Array.from({ length: 37 }, (_, k) => { const th = k/36*1.7*2*Math.PI, rr = 1 + 7*k/36; return `${(rr*Math.cos(th)).toFixed(1)} ${(rr*Math.sin(th)).toFixed(1)}`; }).join('L')}" fill="none" stroke="${BONE}" stroke-width="2.4" stroke-linecap="round"/>`;
const tkTri = `<g transform="scale(.15)" fill="none" stroke="${BONE}" stroke-width="15" stroke-linecap="round">${[0, 120, 240].map(a => `<path transform="rotate(${a})" d="${ARM}"/>`).join('')}</g>`;
const tkTrio = `<circle cy="-4" r="2.4" fill="${BONE}"/><circle cx="-3.6" cy="2.4" r="2.4" fill="${BONE}"/><circle cx="3.6" cy="2.4" r="2.4" fill="${BONE}"/>`;
const TK_DOTS = [[130, [45, 135, 225, 315], tkCurl], [130, [0, 90, 180, 270], tkTri], [146, [45, 135, 225, 315], tkTrio], [146, [0, 90, 180, 270], tkTrio]].map(([r, as, g], i) => `<g class="fade" data-k="td${i}" opacity="0">${as.map(a => { const [x, y] = pt(r, a); return `<g transform="translate(${x} ${y}) rotate(${a})">${g}</g>`; }).join('')}</g>`).join('');
const TETRA = { voice:'tetra', kick:'Tetraskele, castro stone', name:'Tetraskele', seed:'', sw:'20%', lvInHeart:true,
  desc:'The four-armed sister of the triskele, carved beside it on castro stones. Every stronger session sends the fire further out along its arms, one after another, and ratchets it round. When all four burn you have adapted; each level adds a ring of four dots.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle r="150" fill="none"/>${TK_DOTS}${PIV('spin', PIV('tk', PIV('w', TK_PASS(() => `<path d="${TK_ARM}" fill="none" stroke="#0c0c0e" stroke-opacity=".55" stroke-width="${TK_W + 4}" stroke-linecap="round"/>`)
  + TK_PASS(() => `<path d="${TK_ARM}" fill="none" stroke="${BONE}" stroke-width="${TK_W}" stroke-linecap="round"/>`)
  + TK_PASS(i => `<path class="flick" data-k="ta${i}" d="${TK_ARM}" fill="none" stroke="${BASE_RED}" stroke-width="${TK_W}" stroke-linecap="round" pathLength="100" stroke-dasharray="100 200" stroke-dashoffset="100"/>`)
  + TK_PASS(() => `<path d="${TK_ARM}" fill="none" stroke="${SHADE}" stroke-width="5" stroke-linecap="round" transform="translate(2 2)"/>`) + TK_TIERS()), ' tick'))}</g>${LVTEXT().replace('<text ', '<text stroke="#0c0c0e" stroke-width="7" stroke-linejoin="round" paint-order="stroke" ')}</svg>`,
  draw(r, st){ const { t, p, lv } = st;
    if (r.dataset.hold){ $(r,'lv').textContent = NUM(lv); return; }
    rot(r,'w', t*90/N); const f = MODE === 'reset' ? slam : grow;
    for (let i = 0; i < 4; i++) f($(r,'ta'+i),'strokeDashoffset',100*(1 - clamp01(p*4 - i)),px);
    beat($(r,'spin'), 'scale(.92)', 'scale(1.06)', 'scale(.99)');
    for (let i = 0; i < 4; i++) set(r,'td'+i,'opacity', i < TIERS(lv)[0] ? .85 : 0);
    $(r,'lv').textContent = NUM(lv); },
  /* the adaptation: a spin in eight quarter steps (two full turns), each snapping faster than the last, landing square as "Adapted" lands */
  adapt: r => { const steps = [0, .17, .28, .37, .44, .49, .53, .555, SPUN], kf = [{transform:'rotate(0deg)'},{transform:'rotate(-20deg)',offset:.1}];
    steps.slice(1).forEach((o, i) => { kf.push({transform:`rotate(${(i + 1)*90 - 90}deg)`,offset:Math.max(.11, o - .03),easing:'cubic-bezier(.6,0,.3,1.3)'}); kf.push({transform:`rotate(${(i + 1)*90}deg)`,offset:o}); });
    kf.push({transform:`rotate(${(steps.length - 1)*90}deg)`});
    $(r,'spin').animate(kf.filter((k, i, a) => i === 0 || (k.offset ?? 1) >= (a[i - 1].offset ?? 0)),{duration:ADAPT_MS}); glow(r); },
  reset: (r, st) => { if (!RM){ const e = $(r,'spin'); e.getAnimations().forEach(a => a.cancel()); e.animate([{transform:'rotate(-180deg) scale(.08)',opacity:0},{transform:'rotate(10deg) scale(1.08)',opacity:1,offset:.6},{transform:'none',opacity:1}],{duration:1100,easing:'cubic-bezier(.2,.7,.3,1)',fill:'backwards'}); }
    ringPop(tierSmall(r, 'td', st.lv)); } };
/* the double helix: a strand of DNA turning about its own upright axis (asked for: "instead of just spinning like in a circle, it spins around the
   central edge, so you can see the strand moving, three-dimensionally"). It is worked out in space and drawn flat: every point of the two backbones
   has a depth, which gives the ribbon its width and tone and says what passes in front. Each session joins the next base pairs, from the bottom up,
   and turns it on; a whole cycle is one whole turn. Drawn frame by frame (requestAnimationFrame) on the same curves as the other figures. */
const DN_H = 116, DN_R = 54, DN_NR = 14, DN_GROOVE = 2.5, DN_NS = 84, DN_TILT = 8, DN_STUB = .5;
const DN_TONES = [['#857e71', -1.01], ['#b7af9f', -.5], [BONE, 0]];
const dnTurns = lv => 1.3 + .1*Math.min(lv - 1, 4);
/* a point of backbone s at height y (-1 bottom, 1 top): [x, y on the page, depth from -1 (far) to 1 (near)] */
const dnAt = (o, s, y) => { const a = (o.phi*Math.PI/180) + (o.turns + o.tw)*Math.PI*y + s*DN_GROOVE, z = Math.cos(a); return [DN_R*o.amp*Math.sin(a), -DN_H*o.h*y + DN_TILT*z*o.amp, z]; };
const dnW = z => 12.5 + 3.5*z;
/* level marks: the four ends of the strand get their caps (telomeres, which keep a strand from fraying), one per level; a big one is a gilded bead
   on a backbone, a great one a glowing stone. [backbone, height] of each slot */
const DN_MARKS = { ts: [[0, 1], [1, 1], [0, -1], [1, -1]], tb: [[0, .56], [1, -.56], [1, .56], [0, -.56]], tg: [[0, .28], [1, -.28], [1, .28], [0, -.28]] };
const DN_MARK = { ts: `<circle r="10.5" fill="#0c0c0e"/><circle r="8.6" fill="${BONE}"/><circle r="4.4" fill="none" stroke="${SHADE}" stroke-width="2.4"/>`,
  tb: `<circle r="11" fill="#0c0c0e"/><circle r="9" fill="${GILT}"/><circle r="4.6" fill="none" stroke="${GILT_D}" stroke-width="1.8"/>`,
  tg: `<circle r="11" fill="#0c0c0e"/><circle r="9" fill="none" stroke="${GILT}" stroke-width="1.8"/><circle r="6.4" fill="${BASE_RED}" ${GLOW}/>` };
const dnMarks = Object.keys(DN_MARKS).map(k => DN_MARKS[k].map((_, i) => `<g data-k="p${k}${i}"><g class="fade" data-k="${k}${i}" opacity="0">${DN_MARK[k]}</g></g>`).join('')).join('');
const f2 = v => v.toFixed(1);
function dnDraw(r, o){
  let shade = ''; const side = DN_TONES.map(() => ['', '']), D = DN_TONES.map(([, z]) => z);
  for (const s of [0, 1]){
    const P3 = Array.from({ length: DN_NS + 1 }, (_, k) => dnAt(o, s, -1 + 2*k/DN_NS));
    /* the two edges of the ribbon */
    const E = P3.map((q, k) => { const a = P3[Math.max(0, k - 1)], b = P3[Math.min(DN_NS, k + 1)], dx = b[0] - a[0], dy = b[1] - a[1], m = Math.hypot(dx, dy) || 1, w = dnW(q[2])/2*Math.min(1, .35 + o.amp*.65);
      return [f2(q[0] - dy/m*w), f2(q[1] + dx/m*w), f2(q[0] + dy/m*w), f2(q[1] - dx/m*w), f2(q[0] - dy/m*w*.36), f2(q[1] + dx/m*w*.36)]; });
    const tone = k => { const z = (P3[k][2] + P3[k + 1][2])/2; let t = 0; D.forEach((d, i) => { if (z >= d) t = i; }); return t; };
    for (let k = 0; k < DN_NS;){ const t = tone(k); let j = k + 1; while (j < DN_NS && tone(j) === t) j++;
      const L = E.slice(k, j + 1), l = L.map(e => `${e[0]} ${e[1]}`).join('L'), q = L.map(e => `${e[2]} ${e[3]}`);
      side[t][0] += `M${l}M${q.join('L')}`; side[t][1] += `M${l}L${q.slice().reverse().join('L')}Z`; if (t === 2) shade += `M${l}L${L.map(e => `${e[4]} ${e[5]}`).reverse().join('L')}Z`; k = j; }
  }
  side.forEach(([edge, fill], t) => { set(r, 'de' + t, 'd', edge || 'M0 0'); set(r, 'df' + t, 'd', fill || 'M0 0'); });
  set(r, 'dh', 'd', shade || 'M0 0');
  /* the base pairs: two halves reaching for each other from the backbones, of unequal length as real pairs are; joined, they take the accent */
  let bone = '', fire = '', flash = '', heat = 0;
  for (let i = 0; i < DN_NR; i++){
    const y = (-1 + 2*(i + .5)/DN_NR)*.93, a = dnAt(o, 0, y), b = dnAt(o, 1, y), c = i % 2 ? .57 : .43, f = clamp01(o.p*DN_NR - i), open = clamp01(o.gap);
    const at = u => `${f2(a[0] + (b[0] - a[0])*u)} ${f2(a[1] + (b[1] - a[1])*u)}`, reach = (DN_STUB + (1 - DN_STUB)*f)*(1 - open*.55);
    bone += `M${at(0)}L${at(c*reach)}M${at(1)}L${at(1 - (1 - c)*reach)}`;
    if (f > .02){ const g = f*(1 - open*.55); fire += `M${at(0)}L${at(c*g)}M${at(1)}L${at(1 - (1 - c)*g)}`; }
    if (o.lit && f > .45 && f < 1){ const g = c - .16, h = c + .16; flash += `M${at(g)}L${at(h)}`; heat = 1; }
  }
  set(r, 'ro', 'd', bone); set(r, 'rb', 'd', bone); set(r, 'rr', 'd', fire || 'M0 0'); set(r, 'rf', 'd', flash || 'M0 0'); $(r, 'rf').style.opacity = heat;
  /* a mark rides its backbone, and passes behind with it */
  for (const k in DN_MARKS) DN_MARKS[k].forEach(([s, y], i) => { const [x, yy, z] = dnAt(o, s, y), e = $(r, `p${k}${i}`), home = $(r, z < 0 ? 'back' : 'front');
    e.setAttribute('transform', `translate(${f2(x)} ${f2(yy)}) scale(${(.88 + .14*z).toFixed(3)})`); if (e.parentNode !== home) home.appendChild(e); });
}
/* the keyframes of a turn as numbers: values at KO, eased as KE */
const DN_E = [x => x, bez(.4,0,.6,1), x => x, bez(.7,0,1,.6), bez(.2,.6,.4,1), bez(.42,0,.58,1)], DN_DRAWN = bez(.3,.1,.3,1), DN_DRAIN = bez(.4,0,.2,1);
const dnKf = (u, at, vs, es) => { let i = 1; while (i < at.length - 1 && u > at[i]) i++; const w = clamp01((u - at[i - 1])/(at[i] - at[i - 1])), e = es[i - 1] || (x => x); return vs[i - 1] + (vs[i] - vs[i - 1])*e(w); };
function dnState(r){ if (r._dn) return r._dn;
  const S = r._dn = { p: 0, phi: 0, turns: dnTurns(1), acts: [], raf: 0, last: 0, seen: true };
  if (!RM && window.IntersectionObserver) new IntersectionObserver(es => { S.seen = es[es.length - 1].isIntersecting; if (S.seen) dnWake(r); }).observe($(r, 'dnb'));
  return S; }
/* main acts replace each other (a turn, the adaptation, the drain); a poke plays on top. fn(u, o) changes the drawn state o at u from 0 to 1 */
function dnAct(r, ms, fn, main = true){ const S = dnState(r); if (main) S.acts = []; if (!RM) S.acts.push({ t0: performance.now(), ms, fn, main }); dnWake(r); }
function dnFrame(r, now){ const S = r._dn, o = { p: S.p, phi: S.phi, turns: S.turns, tw: 0, amp: 1, h: 1, gap: 0, lit: false };
  S.acts = S.acts.filter(a => now - a.t0 < a.ms); S.acts.forEach(a => a.fn(clamp01((now - a.t0)/a.ms), o));
  /* idle, moving without moving: it sways about its axis, and now and then strains to turn, winds itself tighter and is let go. It never spins */
  if (!RM){ const k = (now % 7000)/7000; o.phi += 10*Math.sin(now/1900) + dnKf(k, [0, .78, .86, .9, .94, .97, 1], [0, 0, -15, -17, 5, -2, 0], [, DN_E[1], DN_E[1], DN_E[3], DN_E[4], DN_E[5]]);
    o.tw += dnKf(k, [0, .78, .86, .9, .94, 1], [0, 0, .1, .11, -.03, 0], [, DN_E[1]]); }
  dnDraw(r, o); }
function dnWake(r){ const S = r._dn;
  if (RM){ dnFrame(r, 0); return; }
  if (S.raf) return;
  const loop = now => { S.raf = 0; if (!r.isConnected || (!S.seen && !S.acts.length)) return;
    if (S.acts.length || now - S.last >= 32){ S.last = now; dnFrame(r, now); }
    S.raf = requestAnimationFrame(loop); };
  dnFrame(r, performance.now()); S.raf = requestAnimationFrame(loop); }
const DNA = { voice:'dna', kick:'The double helix, the thread of life', name:'DNA', seed:'', sw:'20%', lvInHeart:true,
  desc:'The strand every living thing is written in. Every stronger session joins the next pairs across it and turns it a little further round its own axis. When every pair is joined it has come full circle: you have adapted, it spins, and it is copied out again, better wound and with another of its ends capped.',
  svg:`<svg viewBox="-150 -150 300 300" aria-hidden="true"><g class="breathe piv"><circle data-k="dnb" r="150" fill="none"/>${PIV('spin', `<g transform="rotate(14)"><g data-k="back"><path data-k="de0" fill="none" stroke="#0c0c0e" stroke-width="3.6"/><path data-k="df0" fill="${DN_TONES[0][0]}"/><path data-k="de1" fill="none" stroke="#0c0c0e" stroke-width="3.6"/><path data-k="df1" fill="${DN_TONES[1][0]}"/></g>
<g fill="none"><path data-k="ro" stroke="#0c0c0e" stroke-width="12"/><path data-k="rb" stroke="#cfc8ba" stroke-width="8"/><path class="flick" data-k="rr" stroke="${BASE_RED}" stroke-width="8.4"/><path data-k="rf" stroke="#fff" stroke-width="6" stroke-linecap="round" style="filter:drop-shadow(0 0 5px var(--red))"/></g>
<g data-k="front"><path data-k="de2" fill="none" stroke="#0c0c0e" stroke-width="3.6"/><path data-k="df2" fill="${BONE}"/><path data-k="dh" fill="${SHADE}"/>${dnMarks}</g></g>`)}</g>${LVTEXT().replace('<text ', '<text stroke="#0c0c0e" stroke-width="7" stroke-linejoin="round" paint-order="stroke" ')}</svg>`,
  draw(r, st){ const { t, p, lv } = st, S = dnState(r), was = { p: S.p, phi: S.phi }, fresh = !S.set;
    S.set = true; S.p = p; S.phi = t*360/N; S.turns = dnTurns(lv); $(r,'lv').textContent = NUM(lv);
    if (RM || fresh || MODE === 'set'){ if (!r.dataset.dnkeep) S.acts = S.acts.filter(a => !a.main); dnWake(r); return; }
    if (MODE === 'reset'){ dnAct(r, DRAIN, (u, o) => { o.p = was.p + (p - was.p)*DN_DRAIN(u); }); return; }
    /* a turn: the pairs join while it holds still, it winds itself tight and back, and is let go past the mark on the impact. A slip across a level
       opens the whole strand; its pairs are told from the count, not from the fill, so they always run one way */
    const slip = MODE === 'slip', d = S.phi - was.phi, sg = Math.sign(d), m = Math.abs(d), back = was.phi - sg*Math.max(m*.2, 16), kf = [was.phi, was.phi, back, back, S.phi + sg*Math.max(m*.06, 7), S.phi - sg*Math.max(m*.02, 2), S.phi];
    const from = slip && p > was.p ? 1 : was.p;
    dnAct(r, slip ? SLIP : TURN, (u, o) => { o.p = from + (p - from)*DN_DRAWN(clamp01(u/DRAWN)); o.lit = !slip && u < DRAWN; o.phi = dnKf(u, KO, kf, DN_E);
      o.tw += dnKf(u, KO, slip ? [0, 0, -.16, -.16, .1, -.03, 0] : [0, 0, .24, .24, -.12, .04, 0], DN_E); o.amp *= dnKf(u, KO, slip ? [1, 1, 1.05, 1.05, .9, 1.02, 1] : [1, 1, .84, .84, 1.12, .98, 1], DN_E); }); },
  /* the adaptation: it winds back, then spins three whole turns about its axis, wound tighter and tighter, and is let go as "Adapted" lands */
  adapt: r => { dnAct(r, ADAPT_MS, (u, o) => { o.phi += dnKf(u, [0, .1, .14, SPUN, SPUN + .08, 1], [0, -40, -40, 1094, 1080, 1080], [DN_E[1], , bez(.45,0,.3,1), DN_E[5]]);
      o.tw += dnKf(u, [0, .14, SPUN*.8, SPUN, SPUN + .1, 1], [0, .1, .62, -.12, 0, 0], [DN_E[1], DN_E[1], DN_E[3], DN_E[5]]); o.amp *= dnKf(u, [0, .14, SPUN*.8, SPUN, SPUN + .1, 1], [1, .92, .74, 1.16, 1, 1], [DN_E[1], DN_E[1], DN_E[3], DN_E[5]]); });
    glow(r); },
  /* reborn: it is copied out from its middle as it unwinds, a better strand: wound closer, and the new level's end capped */
  reset: r => { dnAct(r, 1300, (u, o) => { const at = [0, .55, .78, 1], es = [bez(.2,.7,.3,1), DN_E[5], DN_E[5]]; o.h *= dnKf(u, at, [.04, 1.07, .985, 1], es); o.amp *= dnKf(u, at, [.12, 1.1, .98, 1], es); o.phi += dnKf(u, at, [-620, 14, -4, 0], es); }); } };
OPTIONS.push(MAZE, TORC, ROSE, TETRA, DNA);
OPTIONS.forEach((o, i) => { o.voice = o.voice || ['wheel','tri','stag','snake'][i]; });
/* each mascot's emblem for its big and great level marks (in a 24 x 24 box, drawn in currentColor: bone for big, the accent for great) */
const mkSpiral = (turns, r1) => 'M' + Array.from({ length: 49 }, (_, k) => { const th = k/48*turns*2*Math.PI, rr = 1 + r1*k/48; return `${(rr*Math.cos(th)).toFixed(1)} ${(rr*Math.sin(th)).toFixed(1)}`; }).join('L');

const FRACTURE = `<svg class="fracture" viewBox="-100 -100 200 200" aria-hidden="true"><path pathLength="100" d="M-84 -31 L-71 -27 L-63 -29 L-56 -17 L-44 -15 L-37 -5 L-27 -8 L-19 -1 L-8 -4 L-3 6 L9 3 L14 13 L26 9 L33 17 L44 14 L52 24 L63 21 L71 29 L84 26"/><path class="b" pathLength="100" d="M-3 6 L-7 15 L-2 22 L-6 31 L-1 40"/><path class="b" pathLength="100" d="M26 9 L29 -2 L37 -7 L41 -18 L50 -22"/><path class="b" pathLength="100" d="M-44 -15 L-47 -26 L-41 -35"/></svg>`;
const ASH = Array.from({length:16},(_,i)=>`<span class="ashf" style="--x:${((i*53)%90)-45}%;--y:${((i*37)%50)-25}%;--s:${2+(i%3)}px;--dx:${((i*29)%40)-20}px;--d:${60+(i%6)*70}ms;--t:${1300+(i%4)*250}ms"></span>`).join('');
const EMBERS = Array.from({length:28},(_,i)=>`<span class="ember" style="--a:${(i*137.5)%360}deg;--d:${(i<14?250:900)+(i%5)*60}ms;--r:${120+(i*37)%90}"></span>`).join('');
const RUNE = `<svg class="rune" viewBox="-100 -100 200 200" aria-hidden="true"><circle class="r1" r="96" pathLength="100" transform="rotate(-90)"/><circle class="r2" r="91"/><path class="r3" d="${Array.from({length:24},(_,i)=>{ const a = pt(87,i*15), b = pt(i%3?84:80,i*15); return `M${a.join(' ')}L${b.join(' ')}`; }).join('')}"/>${Array.from({length:12},(_,i)=>{ const a = pt(96,i*30+15), b = pt(14,i*30+15); return `<line class="r4" style="--d:${(i%4)*90}ms" x1="${a[0]}" y1="${a[1]}" x2="${b[0]}" y2="${b[1]}"/>`; }).join('')}</svg>`;
/* only the chosen mascot is built; the others stay as data */
{ const pick = OPTIONS.find(o => o.voice === CFG.mascot) || OPTIONS[0]; OPTIONS.length = 0; OPTIONS.push(pick); }
const grid = document.getElementById('grid');
const cards = OPTIONS.map(o=>({ o, r: null, t:0, total:0, slips:0, debt:0, tm:0, hit:0, cyc:0, cer:false, phase:null }));
/* draw every card with the current accent and wire its buttons; the cards keep their progress */
function build(){
  grid.innerHTML = (OPTIONS.map((o,i)=>`<article class="card" id="c${i}"><span class="flash"></span><span class="wound"></span><div class="stage${o.bright ? ' nodim' : ''}" data-k="stage" role="button" tabindex="0" aria-label="${CFG.words.poke}" style="--oy:${o.oy || '0%'};--sw:${o.sw || '26%'}"><span class="rays"></span><span class="veil"></span><span class="shock"></span><span class="shock s2"></span><span class="shock s3"></span><span class="hring"></span>${o.svg}${RUNE}<span class="core"></span><span class="seed${o.seed ? '' : ' orb'}" data-k="seed">${o.seed ? `<svg viewBox="-50 -50 100 100"><circle r="47" fill="rgba(12,12,14,.72)" stroke="${BASE_RED}" stroke-width="3"/><circle r="41" fill="none" stroke="${BASE_RED}" stroke-width="1" stroke-dasharray="1.5 4" opacity=".7"/></svg>` : ''}<svg class="sg" viewBox="-50 -50 100 100"><g fill="none" stroke="${BASE_RED}" stroke-linecap="round" stroke-linejoin="round">${o.seed}</g></svg></span><span class="biglv" data-k="biglv"></span>${FRACTURE}${ASH}<span class="stamp">${CFG.words.adapted}</span><span class="lost" data-k="lost" role="status"></span>${EMBERS}</div><div class="plate" data-k="plate"></div><span data-k="count" hidden></span><span data-k="st" hidden></span></article>`).join('')).split(BASE_RED).join(RED);
  OPTIONS.forEach((o,i)=>o.init && o.init(document.getElementById('c'+i)));
  if (RM) document.querySelectorAll('.smil').forEach(a=>a.remove());
  cards.forEach((c,i)=>{
    clearTimeout(c.hit); clearTimeout(c.cyc); clearTimeout(c.tm); c.next = null;
    if (c.cer){ c.cer = false; c.phase = null; }
    c.r = document.getElementById('c'+i);
    MODE = 'set'; paint(c);
    { const sg = $(c.r,'stage'); sg.addEventListener('click', e => poke(c, e)); sg.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' '){ e.preventDefault(); poke(c); } }); }
  });
}
/* where the mascot stands: during the adaptation it shows the completed cycle, otherwise the progress of the current one */
/* phase of a completed cycle: 'adapted' (all red, old level) → 'drained' (red gone, still old level) → 'revealed' (new level shown) → done */
const state = c => { const done = Math.floor(c.t / N), full = c.phase === 'adapted', l = full ? N : c.t % N, lv = c.phase === 'adapted' || c.phase === 'drained' ? done : done + 1; return { t: c.t, l, p: l / N, lv, cyc: full ? done - 1 : done }; };

/* the Ogham tally: one stroke per level cut across a stem line, in groups of five like the letter groups (aicmí) of Ogham, the
   early Irish script cut along the edge of standing stones; it opens with the feather mark that begins an Ogham inscription */
function oghamSVG(lv, fresh){
  const G = 5, step = 6.5, gap = 11, h = 26, mid = 13; let x = 12, strokes = '';
  for (let i = 0; i < lv; i++){ if (i && i % G === 0) x += gap; const last = fresh && i === lv - 1;
    strokes += `<line${last ? ' class="new"' : ''} x1="${(x - 4).toFixed(1)}" y1="${mid + 9}" x2="${(x + 4).toFixed(1)}" y2="${mid - 9}" pathLength="1"/>`; x += step; }
  const w = x + 6;
  return `<svg class="ogham" viewBox="0 0 ${w.toFixed(1)} ${h}" width="${w.toFixed(1)}" height="${h}" role="img" aria-label="${CFG.words.level} ${lv}"><path class="stem" d="M1 ${mid - 6} L6 ${mid} L1 ${mid + 6} M6 ${mid} H${(w - 1).toFixed(1)}"/>${strokes}</svg>`;
}
function plateHTML(lv, fresh){
  if (LVMODE === 'ogham') return oghamSVG(lv, fresh);
  if (LVMODE === 'plaque') return `<div class="plaque">${CFG.words.level} <b>${NUM(lv)}</b></div>`;
  if (LVMODE === 'tally'){
    /* one carved mark per level, struck through in fives: level VI is a struck five and one mark */
    let h = ''; for (let g = 0; g < lv; g += 5){ const n = Math.min(5, lv - g), last = fresh && g + n === lv; h += `<span class="grp${n === 5 ? ' five' : ''}${last && n === 5 ? ' new' : ''}">${Array.from({length: Math.min(n, 4)}, (_, j) => `<i${last && n < 5 && j === n - 1 ? ' class="new"' : ''}></i>`).join('')}</span>`; }
    return `<div class="tally" role="img" aria-label="${CFG.words.level} ${lv}">${h}</div>`; }
  return '';
}
function bump(c, ...cls){ const s = $(c.r,'stage'); s.classList.remove('up','down','shed','hit','adapt','reforge','reveal','burst','strain','lvl','held'); void s.offsetWidth; s.classList.add(...cls); }
function paint(c, msg, pop){
  const st = state(c); c.o.draw(c.r, st);
  const shown = c.phase === 'revealed' ? st.lv - 1 : st.lv; $(c.r,'plate').innerHTML = plateHTML(shown); tierMarks(c.r, st.lv);
  $(c.r,'count').innerHTML = `${['plaque','tally','ogham'].includes(LVMODE) ? '' : `Level <b>${NUM(st.lv)}</b> · `}<span class="${pop==='t'?'pop':''}">${c.total} sessions</span> · <i class="${c.slips?'has':''} ${pop==='s'?'pop':''}">slipped ${c.slips}</i>`;
  const el = $(c.r,'st'), idle = () => `Session ${state(c).l} of ${N}`;
  clearTimeout(c.tm);
  if (msg){ el.textContent = msg; el.classList.add('hot'); c.tm = setTimeout(()=>{ el.textContent = idle(); el.classList.remove('hot'); }, pop === 's' ? 3600 : 1400); }
  else { el.textContent = idle(); el.classList.remove('hot'); }
}
function thud(c){
  if (RM) return;
  $(c.r,'stage').animate([{transform:'none'},{transform:'translateY(8px) scale(1.025,.955)',offset:.16,easing:'cubic-bezier(.2,.7,.3,1)'},{transform:'translateY(-3px) scale(.99,1.015)',offset:.48},{transform:'translateY(1px)',offset:.74},{transform:'none'}],{duration:540});
  c.r.animate([{transform:'none'},{transform:'translateY(3px)',offset:.14},{transform:'translate(-2px,-1px)',offset:.36},{transform:'translate(1px,1px)',offset:.62},{transform:'none'}],{duration:380});
}
function stopCycle(c){ clearTimeout(c.hit); clearTimeout(c.cyc); c.next = null; if (c.r) $(c.r,'stage').classList.remove('held'); if (c.cer){ seedOff(c); c.r.querySelector('.stage > svg:not(.rune):not(.fracture)').getAnimations({ subtree: true }).forEach(a => { if (!(a instanceof CSSAnimation) && !(a instanceof CSSTransition)) a.cancel(); }); c.cer = false; c.phase = null; paint(c); } }
function turn(c){
  stopCycle(c); c.busy = performance.now() + TURN;
  c.t++; c.total++;
  const full = c.t % N === 0, back = c.debt > 0;
  if (back) c.debt--;
  c.cer = full; c.phase = full ? 'adapted' : null;
  MODE = 'turn'; paint(c, full ? 'Adapted.' : back ? 'Regained.' : 'Charged.', 't'); MODE = 'set'; SFX.turn(c);
  c.hit = setTimeout(()=>{ if (full) adaptMoment(c); else { bump(c,'hit'); thud(c); SFX.hit(c); } }, RM ? 0 : HIT);
}
/* the cycle is complete. 1: adapted (all red, the stamp, the one big spin) 2: the red drains while the plan is rebuilt
   3: the new level is revealed 4: the reset bursts in at the new level */
const delay = ms => RM ? 0 : ms;
/* the next adaptation step of a card, with its due time, so a hidden tab's slowed timers can't leave a figure waiting */
function later(c, fn, ms){ clearTimeout(c.cyc); c.next = fn; c.due = performance.now() + ms; c.cyc = setTimeout(() => { c.next = null; fn(); }, ms); }
document.addEventListener('visibilitychange', () => { if (document.hidden) return; const now = performance.now();
  cards.forEach(c => { if (c.next && now >= c.due){ clearTimeout(c.cyc); const fn = c.next; c.next = null; fn(); } }); });
/* a figure hidden while it is held (devoured, fused) comes back on its own shortly after the burst is due, even if the burst never runs */
const holdFor = frames => { const T = DRAIN_MS + REVEAL_MS + 400, k = DRAIN_MS / T; return frames.map((f, i) => Object.assign({}, f, { offset: (f.offset ?? i / (frames.length - 1)) * k })).concat([Object.assign({}, frames[frames.length - 1], { offset: 1, easing: undefined })].map(f => { delete f.easing; return f; })); };
function seedUp(c){
  if (RM) return;
  const sd = $(c.r,'seed'), T = DRAIN_MS + REVEAL_MS, k = (ms, o) => Object.assign({ offset: ms/T }, o);
  sd.animate([{opacity:0,transform:'scale(.2)',filter:'brightness(1)'},k(234,{opacity:.85,transform:'scale(.42)'}),k(520,{opacity:.7,transform:'scale(.36)'}),k(877,{opacity:.95,transform:'scale(.66)'}),k(1160,{opacity:.85,transform:'scale(.58)'}),k(1521,{opacity:1,transform:'scale(.95)'}),k(1800,{transform:'scale(.9)'}),k(DRAIN_MS-150,{transform:'scale(1.06)',filter:'brightness(1.3)',easing:'cubic-bezier(.6,0,.9,.4)'}),k(DRAIN_MS+230,{opacity:1,transform:'scale(.24)',filter:'brightness(3)'}),k(DRAIN_MS+420,{opacity:0,transform:'scale(.5)',filter:'brightness(3)'}),{opacity:0,transform:'scale(.5)'}],{duration:T});
  const slit = sd.querySelector('.slit'); if (slit) slit.animate([{transform:'scaleX(1.6)'},{transform:'scaleX(1.4)',offset:DRAIN_MS/T*.7},{transform:'scaleX(.9)',offset:(DRAIN_MS-150)/T},{transform:'scaleX(.25)',offset:(DRAIN_MS+230)/T},{transform:'scaleX(.25)'}],{duration:T});
  const kb = (ms, y) => ({ offset: ms/T, transform: `translateY(${y}px)` });
  [['.lt',42],['.lb',-42]].forEach(([q,y]) => { const e = sd.querySelector(q); if (e) e.animate([kb(0,0), Object.assign(kb(DRAIN_MS-190,0),{easing:'cubic-bezier(.5,0,.9,.5)'}), kb(DRAIN_MS-70,y), Object.assign(kb(DRAIN_MS+20,y),{easing:'cubic-bezier(.2,.7,.3,1)'}), kb(DRAIN_MS+170,0), kb(T,0)],{duration:T}); });
  if (!c.o.still) sd.querySelector('.sg').animate([{transform:'rotate(0deg)',easing:'cubic-bezier(.3,0,.7,1)'},{transform:'rotate(240deg)',offset:(DRAIN_MS-150)/T,easing:'cubic-bezier(.5,0,.9,.5)'},{transform:'rotate(900deg)',offset:(DRAIN_MS+230)/T},{transform:'rotate(900deg)'}],{duration:T});
}
const seedOff = c => { if (c.r) $(c.r,'lv').getAnimations().forEach(a=>a.cancel()); if (c.r && c.o.longSpin) $(c.r,'spin').getAnimations().forEach(a=>a.cancel()); if (c.r && c.r.dataset.hold){ delete c.r.dataset.hold; c.r.querySelectorAll('[data-k=sc],[data-k^=arm]').forEach(e=>e.getAnimations().forEach(a=>a.cancel())); } const sd = c.r && $(c.r,'seed'); if (sd) [sd, ...sd.querySelectorAll('.sg, .slit, .lid')].forEach(e=>e.getAnimations().forEach(a=>a.cancel())); };
function adaptMoment(c){
  bump(c,'hit','up','adapt');
  c.r.classList.remove('adaptc'); void c.r.offsetWidth; c.r.classList.add('adaptc');
  if (!RM) c.o.adapt(c.r);
  SFX.adapt(c);
  later(c, () => drainPhase(c), delay(ADAPT_MS));
}
function drainPhase(c){
  c.phase = 'drained';
  bump(c,'reforge');
  if (c.o.shedOnReset){ c.r.classList.add('snap'); MODE = 'set'; paint(c); void c.r.offsetWidth; c.r.classList.remove('snap'); }
  else if (c.o.devour && !RM){ c.r.dataset.hold = '1'; MODE = 'set'; paint(c); c.o.devour(c.r); }
  else { MODE = 'reset'; paint(c); MODE = 'set'; }
  const s = $(c.r,'stage'); s.classList.add('shed');
  if (!RM && c.o.lvInHeart) $(c.r,'lv').animate([{opacity:1,transform:'scale(1)'},{opacity:1,transform:'scale(1.15)',offset:.06},{opacity:0,transform:'scale(.3)',offset:.2}],{duration:DRAIN_MS+REVEAL_MS,fill:'forwards'});
  else if (!RM) $(c.r,'lv').animate([{transform:'scale(1)'},{transform:'scale(1.2)',offset:.12},{transform:'scale(1)',offset:.3},{transform:'scale(1.2)',offset:.45},{transform:'scale(1)',offset:.63},{transform:'scale(1.2)',offset:.78},{transform:'scale(1)'}],{duration:1950});
  seedUp(c); SFX.drain(c);
  later(c, () => revealPhase(c), delay(DRAIN_MS));
}
function revealPhase(c){
  c.phase = 'revealed';
  const s = $(c.r,'stage');
  $(c.r,'biglv').textContent = NUM(state(c).lv);
  { const st = $(c.r,'stage').getBoundingClientRect(), pl = $(c.r,'plate').getBoundingClientRect(); $(c.r,'stage').style.setProperty('--fly', `${Math.round(pl.top + pl.height/2 - (st.top + st.height/2))}px`); }
  s.classList.remove('reveal'); void s.offsetWidth; s.classList.add('reveal');
  MODE = 'set'; paint(c); SFX.reveal(c);
  if (!RM){ const lvl = $(c.r,'lv'); lvl.getAnimations().forEach(a=>a.cancel()); lvl.animate([{opacity:0},{opacity:0,offset:.9},{opacity:1}],{duration:2600}); }
  later(c, () => burstPhase(c), delay(REVEAL_MS));
}
function burstPhase(c){
  c.busy = performance.now() + 1500; c.cer = false; c.phase = null; delete c.r.dataset.hold;
  paint(c);
  { const pl = $(c.r,'plate'); pl.innerHTML = plateHTML(state(c).lv, true); pl.classList.remove('pop'); void pl.offsetWidth; pl.classList.add('pop'); }
  bump(c,'burst');
  c.r.classList.remove('burstc'); void c.r.offsetWidth; c.r.classList.add('burstc');
  SFX.burst(c, N);
  if (RM) return;
  $(c.r,'lv').animate([{transform:'scale(2.8)',opacity:.2},{transform:'scale(.85)',opacity:1,offset:.45},{transform:'scale(1.08)',offset:.7},{transform:'scale(1)',opacity:1}],{duration:900,easing:'cubic-bezier(.2,.8,.3,1)'});
  c.r.querySelector('.stage > svg:not(.rune)').animate([{transform:'scale(.84)',filter:'brightness(.35) saturate(.2)'},{transform:'scale(.7)',filter:'brightness(.25) saturate(.2)',offset:.05,easing:'linear'},{transform:'scale(.7)',filter:'brightness(3.2) saturate(1.6)',offset:.08,easing:'cubic-bezier(.1,.9,.2,1)'},{transform:'scale(1.18)',filter:'brightness(1.6) saturate(1.3)',offset:.3,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'scale(.95)',filter:'brightness(1.1)',offset:.55,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'scale(1.025)',offset:.78},{transform:'scale(1)',filter:'none'}],{duration:1600});
  $(c.r,'stage').animate([{transform:'none'},{transform:'translateY(10px)',offset:.08},{transform:'translateY(-4px)',offset:.3},{transform:'none'}],{duration:600,easing:'ease-out'});
  if (c.o.reset) c.o.reset(c.r, state(c));
  tierPop(c.r, state(c).lv);
  ringsOut(c, N);
}
function ringsOut(c, n){
  const st = $(c.r,'stage'), gap = Math.min(130, 1300 / Math.max(n, 1));
  st.querySelectorAll('.sring').forEach(e => e.remove());
  const shown = Math.min(n, 240); if (shown < n) console.info(`cycle of ${n} sessions: drawing ${shown} rings`);
  for (let i = 0; i < shown; i++){ const e = document.createElement('span'); e.className = 'sring'; e.style.setProperty('--d', `${Math.round(i * gap)}ms`); e.style.setProperty('--s', (1.25 + .35 * (i % 3)).toFixed(2)); st.appendChild(e); }
  setTimeout(() => st.querySelectorAll('.sring').forEach(e => e.remove()), shown * gap + 1400);
}
/* a slip loses one step; when that step was the first of a level, the level (an adaptation) is lost with it and the notice says so */
function slip(c){ stopCycle(c); if (!c.t) return; c.busy = performance.now() + SLIP + 900; const lv0 = state(c).lv; c.t--; c.slips++; c.debt++; const lv1 = state(c).lv, level = lv1 < lv0;
  const lost = $(c.r,'lost'); lost.textContent = level ? CFG.words.regressed : ''; lost.classList.toggle('lvl', level);
  MODE = 'slip'; paint(c, level ? 'Regressed.' : '', 's'); MODE = 'set'; SFX.slip(c, level);
  const sg = $(c.r,'stage'); sg.style.setProperty('--sa', `${STRAIN_AT}ms`); sg.style.setProperty('--sd', `${SLIP_HIT - STRAIN_AT}ms`); if (!RM) bump(c,'strain');
  c.hit = setTimeout(()=>{ bump(c, 'down', ...(level ? ['lvl'] : [])); c.r.classList.remove('lostc','lvl'); void c.r.offsetWidth; c.r.classList.add('lostc'); c.r.classList.toggle('lvl', level); }, RM ? 0 : SLIP_HIT); }
/* a held session: results within the noise of the recent ones. It is logged (the lifetime count goes up) but gains and loses no step,
   breaks no run and starts no decline; the figure plants itself where it stands */
function held(c){ stopCycle(c); c.total++; c.busy = performance.now() + HELD;
  MODE = 'set'; paint(c, 'Held.', 't'); SFX.held(c);
  const sg = $(c.r,'stage'); sg.style.setProperty('--hd', `${HELD}ms`); sg.style.setProperty('--ha', `${HELD_AT}ms`); if (!RM) bump(c,'held'); }
/* a poke (clicking or tapping the mascot): one of each mascot's nine reactions, picked at random and never the same twice running, each with a
   sound style in the mascot's voice on a random note of its scale. Each reaction moves one part (q, a selector inside the figure; none = the whole
   figure) and is added on top of whatever that part is doing. It changes nothing; it is ignored while a result or the adaptation is playing */
const PK = {
  spring: a => [{transform:'rotate(0deg)'},{transform:`rotate(${a}deg)`,offset:.28,easing:'cubic-bezier(.3,0,.4,1)'},{transform:`rotate(${-a*.25}deg)`,offset:.58},{transform:`rotate(${a*.08}deg)`,offset:.8},{transform:'rotate(0deg)'}],
  jitter: a => [0, a, -a, a*.8, -a*.8, a*.6, -a*.5, a*.3, -a*.2, 0].map((v, i, l) => ({ transform:`rotate(${v}deg)`, offset: i/(l.length - 1) })),
  shake: a => [0, -a, a*.85, -a*.6, a*.35, -a*.12, 0].map((v, i, l) => ({ transform:`rotate(${v}deg)`, offset: i/(l.length - 1) })),
  hop: h => [{transform:'none'},{transform:'translateY(3px) scale(1.05,.93)',offset:.14},{transform:`translateY(${-h}px) scale(.97,1.04)`,offset:.42,easing:'cubic-bezier(.5,0,.9,.6)'},{transform:'translateY(3px) scale(1.06,.92)',offset:.66},{transform:'translateY(-2px) scale(.99,1.01)',offset:.84},{transform:'none'}],
  squish: () => [{transform:'none'},{transform:'scale(1.14,.82)',offset:.18,easing:'cubic-bezier(.2,.8,.3,1)'},{transform:'scale(.9,1.12)',offset:.42},{transform:'scale(1.05,.96)',offset:.64},{transform:'scale(.99,1.01)',offset:.84},{transform:'none'}],
  scale: k => [{transform:'scale(1)'},{transform:`scale(${k})`,offset:.25,easing:'cubic-bezier(.3,0,.4,1)'},{transform:`scale(${1 + (1-k)*.4})`,offset:.55},{transform:`scale(${1 - (1-k)*.1})`,offset:.8},{transform:'scale(1)'}],
  ripple: () => [{transform:'none'},{transform:'scale(1.06,.94)',offset:.2},{transform:'scale(.95,1.05)',offset:.42},{transform:'scale(1.03,.97)',offset:.64},{transform:'scale(.99,1.01)',offset:.84},{transform:'none'}],
  rise: h => [{transform:'none'},{transform:`translateY(${-h}px)`,offset:.4,easing:'cubic-bezier(.4,0,.6,1)'},{transform:`translateY(${-h}px)`,offset:.55,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'none'}],
  sway: x => [0, -x, x*.7, -x*.35, 0].map((v, i, l) => ({ transform:`translateX(${v}px)`, offset: i/(l.length - 1) })),
  flip: () => [{transform:'scaleX(1)'},{transform:'scaleX(.06)',offset:.25,easing:'cubic-bezier(.5,0,1,1)'},{transform:'scaleX(1)',offset:.5,easing:'cubic-bezier(0,0,.5,1)'},{transform:'scaleX(.06)',offset:.72,easing:'cubic-bezier(.5,0,1,1)'},{transform:'scaleX(1)'}],
};
const FB = { transformBox:'fill-box', transformOrigin:'50% 50%' };
const POKE = {
  wheel: [
    { n:'nudge', s:'up', q:'[data-k=spin]', ms:700, kf: PK.spring(24) },
    { n:'backspin', s:'down', q:'[data-k=spin]', ms:760, kf: PK.spring(-32) },
    { n:'rattle', s:'rattle', q:'[data-k=spin]', ms:520, kf: PK.jitter(3) },
    { n:'hop', s:'land', ms:650, kf: PK.hop(16) },
    { n:'squish', s:'squish', ms:620, kf: PK.squish() },
    { n:'wobble', s:'wobble', ms:620, kf: PK.shake(8) },
    { n:'hub', s:'pulse', q:'[data-k=hub]', ms:650, kf: PK.scale(1.5), o: FB },
    { n:'spring', s:'snap', q:'[data-k=spin]', ms:600, kf: PK.scale(1.12) },
    { n:'roll', s:'float', ms:900, kf: [{transform:'none'},{transform:'translateX(14px) rotate(40deg)',offset:.4,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'translateX(-3px) rotate(-8deg)',offset:.75},{transform:'none'}] },
  ],
  tri: [
    { n:'whirl', s:'up', q:'[data-k=spin]', ms:750, kf: PK.spring(40) },
    { n:'unwind', s:'down', q:'[data-k=spin]', ms:720, kf: PK.spring(-30) },
    { n:'jitter', s:'rattle', q:'[data-k=spin]', ms:520, kf: PK.jitter(3.5) },
    { n:'hop', s:'land', ms:650, kf: PK.hop(16) },
    { n:'squish', s:'squish', ms:620, kf: PK.squish() },
    { n:'wobble', s:'wobble', ms:620, kf: PK.shake(9) },
    { n:'coil', s:'pulse', q:'[data-k=coil]', ms:650, kf: PK.scale(.82) },
    { n:'flip', s:'snap', ms:700, kf: PK.flip() },
    { n:'float', s:'float', ms:950, kf: PK.rise(12) },
  ],
  /* the stag never rotates about its middle (it swung from the top of the skull): it nods, rears, looks aside, and tilts only from its jaw */
  stag: [
    { n:'nod', s:'wobble', ms:700, kf: [{transform:'none'},{transform:'translateY(7px) scale(1,.96)',offset:.2},{transform:'none',offset:.42},{transform:'translateY(5px) scale(1,.97)',offset:.62},{transform:'none'}] },
    { n:'rear', s:'land', ms:650, kf: PK.hop(16) },
    { n:'squish', s:'squish', ms:620, kf: PK.squish() },
    { n:'look', s:'float', ms:950, kf: [{transform:'none'},{transform:'translateX(-9px) scaleX(.9)',offset:.25,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'translateX(-9px) scaleX(.9)',offset:.38,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'translateX(9px) scaleX(.9)',offset:.65,easing:'cubic-bezier(.4,0,.6,1)'},{transform:'none'}] },
    { n:'shudder', s:'down', ms:520, kf: PK.sway(4) },
    { n:'tilt', s:'up', q:'[data-k=fig]', ms:800, kf: PK.shake(5) },
    { n:'antlers', s:'rattle', q:'[data-k=ant]', ms:560, kf: PK.jitter(3), o: { transformBox:'fill-box', transformOrigin:'50% 100%' } },
    { n:'clack', s:'snap', q:'[data-k=mand]', ms:420, kf: [{transform:'none'},{transform:'translateY(9px)',offset:.2},{transform:'none',offset:.4},{transform:'translateY(6px)',offset:.62},{transform:'none',offset:.82},{transform:'none'}] },
    { n:'glare', s:'pulse', q:'.eyeglow', ms:800, kf: [{transform:'scale(1)',filter:'none'},{transform:'scale(1.6)',filter:'brightness(1.8)',offset:.2},{transform:'scale(1.4)',filter:'brightness(1.5)',offset:.6},{transform:'scale(1)',filter:'none'}], o: FB },
  ],
  /* only the serpent moves, never its ring */
  snake: [
    { n:'slide', s:'up', q:'[data-k=snk]', ms:720, kf: PK.spring(18) },
    { n:'recoil', s:'down', q:'[data-k=snk]', ms:700, kf: PK.spring(-14) },
    { n:'shiver', s:'rattle', q:'[data-k=snk]', ms:520, kf: PK.jitter(2.5) },
    { n:'hop', s:'land', q:'[data-k=snk]', ms:650, kf: PK.hop(14) },
    { n:'tighten', s:'squish', q:'[data-k=snk]', ms:650, kf: PK.scale(.86) },
    { n:'ripple', s:'wobble', q:'[data-k=snk]', ms:650, kf: PK.ripple() },
    { n:'puff', s:'pulse', q:'[data-k=snk]', ms:800, kf: [{transform:'scale(1)'},{transform:'scale(1.08)',offset:.25},{transform:'scale(1.08)',offset:.6},{transform:'scale(1)'}] },
    { n:'snap', s:'snap', q:'[data-k=snk]', ms:500, kf: PK.scale(1.04), fx: r => { $(r,'jaw').beginElement(); $(r,'jaw2').beginElement(); } },
    { n:'rise', s:'float', q:'[data-k=snk]', ms:950, kf: PK.rise(12) },
  ],
};
POKE.spiral = [
  { n:'wind', s:'up', q:'[data-k=coil]', ms:700, kf: PK.spring(30) },
  { n:'unwind', s:'down', q:'[data-k=coil]', ms:720, kf: PK.spring(-26) },
  { n:'shiver', s:'rattle', q:'[data-k=coil]', ms:520, kf: PK.jitter(3) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(16) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'tighten', s:'pulse', q:'[data-k=coil]', ms:650, kf: PK.scale(.84) },
  { n:'wobble', s:'wobble', ms:620, kf: PK.shake(8) },
  { n:'flip', s:'snap', ms:700, kf: PK.flip() },
  { n:'float', s:'float', ms:950, kf: PK.rise(12) },
];
/* the oak bends from its trunk (the crown's pivot is the top of the trunk) and grips with its roots; the whole tree never rotates about its middle */
POKE.oak = [
  { n:'sway', s:'up', q:'[data-k=crown]', ms:900, kf: PK.shake(6) },
  { n:'shake', s:'rattle', q:'[data-k=crown]', ms:560, kf: PK.jitter(2.5) },
  { n:'bow', s:'down', q:'[data-k=crown]', ms:800, kf: [{transform:'none'},{transform:'scale(1,.9)',offset:.3},{transform:'scale(1,1.04)',offset:.65},{transform:'none'}] },
  { n:'grip', s:'squish', q:'[data-k=roots]', ms:600, kf: [{transform:'none'},{transform:'scale(1.06,.85)',offset:.25},{transform:'scale(.98,1.04)',offset:.6},{transform:'none'}] },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'rustle', s:'wobble', q:'[data-k=leaves]', ms:650, kf: PK.ripple(), o: FB },
  { n:'bloom', s:'pulse', q:'[data-k=leaves]', ms:700, kf: PK.scale(1.08), o: FB },
  { n:'squish', s:'snap', ms:620, kf: PK.squish() },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
POKE.maze = [
  { n:'turn', s:'up', q:'[data-k=w1]', ms:800, kf: PK.spring(28) },
  { n:'unlock', s:'down', q:'[data-k=w3]', ms:800, kf: PK.spring(-36) },
  { n:'grind', s:'rattle', q:'[data-k=w2]', ms:560, kf: PK.jitter(4) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'ripple', s:'wobble', q:'[data-k=spin]', ms:650, kf: PK.ripple() },
  { n:'heart', s:'pulse', q:'[data-k=core]', ms:650, kf: PK.scale(1.5), o: FB },
  { n:'click', s:'snap', q:'[data-k=w0]', ms:500, kf: PK.jitter(2) },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
POKE.torc = [
  { n:'swing', s:'up', q:'[data-k=twist]', ms:900, kf: PK.spring(9) },
  { n:'open', s:'down', q:'[data-k=kgr]', ms:700, kf: PK.spring(-7) },
  { n:'jingle', s:'rattle', q:'[data-k=twist]', ms:520, kf: PK.jitter(2.5) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'wobble', s:'wobble', ms:620, kf: PK.shake(7) },
  { n:'close', s:'pulse', q:'[data-k=kgl]', ms:700, kf: PK.spring(-4) },
  { n:'shine', s:'snap', q:'[data-k=twist]', ms:700, kf: [{filter:'none'},{filter:'brightness(1.6) drop-shadow(0 0 3px var(--red))',offset:.3},{filter:'none'}] },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
POKE.rose = [
  { n:'turn', s:'up', q:'[data-k=bloom]', ms:750, kf: PK.spring(30) },
  { n:'back', s:'down', q:'[data-k=bloom]', ms:720, kf: PK.spring(-24) },
  { n:'shimmer', s:'rattle', q:'[data-k=bloom]', ms:520, kf: PK.jitter(3) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'wobble', s:'wobble', ms:620, kf: PK.shake(8) },
  { n:'bloom', s:'pulse', q:'[data-k=bloom]', ms:700, kf: PK.scale(1.12) },
  { n:'close', s:'snap', q:'[data-k=bloom]', ms:600, kf: PK.scale(.82) },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
POKE.tetra = [
  { n:'quarter', s:'up', q:'[data-k=w]', ms:760, kf: PK.spring(45) },
  { n:'back', s:'down', q:'[data-k=w]', ms:720, kf: PK.spring(-24) },
  { n:'ratchet', s:'rattle', q:'[data-k=w]', ms:520, kf: PK.jitter(3.5) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'wobble', s:'wobble', ms:620, kf: PK.shake(8) },
  { n:'tighten', s:'pulse', q:'[data-k=w]', ms:650, kf: PK.scale(.84) },
  { n:'flip', s:'snap', ms:700, kf: PK.flip() },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
/* the strand's own pokes move it in space (fx), about its axis; never a whole turn, which stays for the adaptation */
const DN_STILL = [{transform:'none'},{transform:'none'}], dnSpring = (r, ms, key, a) => dnAct(r, ms, (u, o) => { o[key] += dnKf(u, [0, .28, .58, .8, 1], [0, a, -a*.25, a*.08, 0], [bez(.2,.7,.3,1), bez(.3,0,.4,1), DN_E[5], DN_E[5]]); }, false);
POKE.dna = [
  { n:'twirl', s:'up', ms:1150, kf: DN_STILL, fx: r => dnSpring(r, 1150, 'phi', 120) },
  { n:'back', s:'down', ms:800, kf: DN_STILL, fx: r => dnSpring(r, 800, 'phi', -70) },
  { n:'shiver', s:'rattle', ms:520, kf: DN_STILL, fx: r => dnAct(r, 520, (u, o) => { o.phi += 11*Math.sin(u*46)*(1 - u); }, false) },
  { n:'hop', s:'land', ms:650, kf: PK.hop(14) },
  { n:'squish', s:'squish', ms:620, kf: PK.squish() },
  { n:'wobble', s:'wobble', ms:620, kf: PK.shake(8) },
  { n:'coil', s:'pulse', ms:800, kf: DN_STILL, fx: r => { dnSpring(r, 800, 'tw', .55); dnSpring(r, 800, 'amp', -.16); } },
  { n:'unzip', s:'snap', ms:700, kf: DN_STILL, fx: r => dnAct(r, 700, (u, o) => { o.gap = dnKf(u, [0, .3, .5, .62, 1], [0, 1, 1, 0, 0], [DN_E[1], , DN_E[3]]); o.amp *= 1 + .1*o.gap; }, false) },
  { n:'rise', s:'float', ms:950, kf: PK.rise(10) },
];
function poke(c, e){
  const now = performance.now(), sg = $(c.r,'stage');
  if (c.cer || now < (c.busy || 0) || now - (c.poked || 0) < 280) return;
  c.poked = now;
  const all = POKE[c.o.voice], pick = all.filter(x => x.n !== c.lastPoke), x = pick[Math.floor(Math.random()*pick.length)];
  c.lastPoke = sg.dataset.poke = x.n; SFX.poke(c, x.s, Math.floor(Math.random()*5));
  if (RM) return;
  const fig = c.r.querySelector('.stage > svg:not(.rune):not(.fracture)'), el = x.q ? fig.querySelector(x.q) : fig;
  if (!el){ console.error(`poke ${x.n}: no ${x.q} in the ${c.o.voice}`); return; }
  if (c.pokeAnim) c.pokeAnim.cancel();
  if (x.o) Object.assign(el.style, x.o);
  c.pokeAnim = el.animate(x.kf, { duration: x.ms, easing: 'ease-out', composite: 'add' });
  if (x.fx) x.fx(c.r);
  const R = sg.getBoundingClientRect(), px = e && e.clientX ? e.clientX - R.left : R.width/2, py = e && e.clientY ? e.clientY - R.top : R.height/2;
  const ring = document.createElement('span'); ring.className = 'pring'; ring.style.left = `${Math.round(px)}px`; ring.style.top = `${Math.round(py)}px`;
  sg.appendChild(ring); ring.addEventListener('animationend', () => ring.remove()); setTimeout(() => ring.remove(), 900);
}
function reset(c){ clearTimeout(c.hit); clearTimeout(c.cyc); c.next = null; seedOff(c); c.cer = false; c.phase = null; c.t = 0; c.total = 0; c.slips = 0; c.debt = 0; paint(c); }

/* the bridge: the app sends {cmd, ...}; nothing here knows about workouts */
const c = cards[0];
const place = m => { stopCycle(c); N = Math.max(1, m.length); c.t = (m.level - 1) * N + m.step; c.debt = 0; MODE = 'set'; paint(c); };
const SET_SOUND = { full: () => SFX.hit(c), beyond: () => { SFX.hit(c); setTimeout(() => SFX.poke(c, POKE[c.o.voice][0].s, 4), 170); }, soft: () => SFX.poke(c, POKE[c.o.voice][0].s, 0) };
let starting = 0, saying = [];
/* the result's word lands on the figure at the move's own impact and stays; the note under it fades in once all is still.
   An adaptation has its own stamp ("Adapted"), which only shows while it moves, so with reduced motion its word is said
   like the others; a lost level has its own word too, and a step back has none: only their note is said */
const LANDS = { charged: HIT + 60, held: HELD_AT, ...(RM && { adapted: HIT + 60 }) };
const ENDS = { charged: TURN + 300, held: HELD + 300, slipped: SLIP + 500, regressed: SLIP + 2300, adapted: HIT + ADAPT_MS + DRAIN_MS + REVEAL_MS + 1700 };
const stageOf = () => $(c.r, 'stage');
function hush(){ saying.forEach(clearTimeout); saying = []; c.r.querySelectorAll('.said, .note').forEach(e => e.remove()); }
function add(host, cls, text){ const e = document.createElement('span'); e.className = cls; e.textContent = text; host.appendChild(e); }
function say(m){
  if (m.word && LANDS[m.move]) saying.push(setTimeout(() => add(stageOf(), `said ${m.move}`, m.word), delay(LANDS[m.move])));
  if (m.note) saying.push(setTimeout(() => add(c.r, 'note', m.note), delay(ENDS[m.move])));
}
const DO = {
  place: m => { clearTimeout(starting); place(m); },
  /* a session's end: shown where it stood, then the move */
  move: m => { clearTimeout(starting); hush(); place(m); starting = setTimeout(() => { ({ charged: turn, adapted: turn, held, slipped: slip, regressed: slip })[m.move](c); say(m); }, m.wait ?? 700); },
  /* chosen for the first time: it comes out of the dark, stirs twice, and the note fades in */
  awake: m => {
    hush(); reset(c); place(CFG);
    if (!RM) stageOf().animate([{ opacity: 0, transform: 'scale(.86)' }, { opacity: 1, transform: 'none' }], { duration: 1400, easing: 'ease-out' });
    saying.push(setTimeout(() => poke(c), 1100), setTimeout(() => poke(c), 2300), setTimeout(() => add(c.r, 'note', m.note), 3000));
  },
  set: m => SET_SOUND[m.tier](),
  sound: m => { SFX.on = m.on; },
  wake: () => SFX.wake()
};
addEventListener('message', e => { if (e.source !== parent) return; const f = DO[e.data && e.data.cmd]; if (f) f(e.data); else console.warn('unknown mascot command', e.data); });
document.body.className = `lv-${LVMODE}`;
build();
place(CFG);
document.addEventListener('pointerdown', () => SFX.wake(), { once: true });
window.mascotReady = true;
}
