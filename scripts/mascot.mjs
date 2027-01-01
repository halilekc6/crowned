// Draws crowned's status animations (512x512 GIF, 25 frames per second) from plain shapes.
// Usage: bun scripts/mascot.mjs <out dir> [name...]   SHEET=<file.png> also writes an overview.
// Each scene has a length of n * d hundredths of a second; f(t, i) draws moment t (0..1), with i = t * n.
import { writeFileSync } from 'node:fs'
import zlib from 'node:zlib'
const N = 512, Z = N / 476, SS = 4, M = N * SS, K = Z * SS // scenes are drawn on a 476x476 canvas
const DELAY = 4 // hundredths of a second per frame
const C = { bg: [4,23,55], body: [237,115,88], black: [3,7,13], cream: [232,228,218], steel: [125,134,160], light: [190,197,214],
  wood: [168,112,62], wood2: [214,160,96], wood3: [138,88,48], yellow: [246,205,84], orange: [255,152,46], red: [226,76,70], blue: [84,164,232],
  deep: [30,92,170], foam: [214,238,250], green: [104,200,120], dark: [44,54,88], shadow: [2,14,36], print: [36,84,160] }
let buf
const I = [1,0,0,1,0,0]
const mul = (m, n) => [m[0]*n[0]+m[2]*n[1], m[1]*n[0]+m[3]*n[1], m[0]*n[2]+m[2]*n[3], m[1]*n[2]+m[3]*n[3], m[0]*n[4]+m[2]*n[5]+m[4], m[1]*n[4]+m[3]*n[5]+m[5]]
const T = (x, y) => [1,0,0,1,x,y], S = (x, y = x) => [x,0,0,y,0,0]
const R = d => { const a = d*Math.PI/180, c = Math.cos(a), s = Math.sin(a); return [c,s,-s,c,0,0] }
const at = (...ms) => ms.reduce(mul, I)
const pt = (m, x, y) => [m[0]*x+m[2]*y+m[4], m[1]*x+m[3]*y+m[5]]
function shape(m, x0, y0, x1, y1, test, col) {
  const q = [[x0,y0],[x1,y0],[x0,y1],[x1,y1]].map(([x,y]) => pt(m, x, y))
  const xs = q.map(p => p[0]*K), ys = q.map(p => p[1]*K), d = m[0]*m[3]-m[1]*m[2]
  for (let j = Math.max(0, Math.floor(Math.min(...ys))); j <= Math.min(M-1, Math.max(...ys)); j++)
    for (let i = Math.max(0, Math.floor(Math.min(...xs))); i <= Math.min(M-1, Math.max(...xs)); i++) {
      const X = (i+.5)/K-m[4], Y = (j+.5)/K-m[5], x = (m[3]*X-m[2]*Y)/d, y = (m[0]*Y-m[1]*X)/d
      if (x >= x0 && x < x1 && y >= y0 && y < y1 && (!test || test(x, y))) { const o = (j*M+i)*3; buf[o] = col[0]; buf[o+1] = col[1]; buf[o+2] = col[2] }
    }
}
const rect = (m, x, y, w, h, col) => shape(m, x, y, x+w, y+h, null, col)
const round = (m, x, y, w, h, r, col) => shape(m, x, y, x+w, y+h, (a, b) => { const dx = Math.max(x+r-a, a-x-w+r, 0), dy = Math.max(y+r-b, b-y-h+r, 0); return dx*dx+dy*dy <= r*r }, col)
const oval = (m, x, y, rx, ry, col) => shape(m, x-rx, y-ry, x+rx, y+ry, (a, b) => ((a-x)/rx)**2+((b-y)/ry)**2 <= 1, col)
const ring = (m, x, y, r, w, col) => shape(m, x-r, y-r, x+r, y+r, (a, b) => { const q = Math.hypot(a-x, b-y); return q <= r && q >= r-w }, col)
function line(x0, y0, x1, y1, w, col, m = I) { const l = Math.hypot(x1-x0, y1-y0); round(at(m, T(x0,y0), R(Math.atan2(y1-y0, x1-x0)*180/Math.PI)), -w/2, -w/2, l+w, w, w/2, col) }

// The creature; origin = middle of the feet. Returns the hand positions.
function creature(m, o = {}) {
  const { eyes = 'open', la = 0, ra = 0, legs = [0,0,0,0], lx = 0, ly = 0, reach = 0 } = o
  ;[-88, -42, 30, 76].forEach((x, i) => round(at(m, T(x+13, -60), R(legs[i])), -13, -12, 26, 72, 7, C.body))
  const L = at(m, T(-98, -115), R(-la)), Rr = at(m, T(98, -115), R(ra))
  round(L, -42-reach, -22, 56+reach, 44, 9, C.body); round(Rr, -14, -22, 56+reach, 44, 9, C.body)
  round(m, -102, -175, 204, 120, 12, C.body)
  for (const x of [-76, 54]) {
    if (eyes === 'open') round(m, x+lx, -153+ly, 27, 27, 5, C.black)
    if (eyes === 'slit') round(m, x-3, -142, 34, 10, 5, C.black)
    if (eyes === 'happy') { shape(m, x-5, -156, x+33, -136, (a, b) => { const q = Math.hypot(a-x-14, b+137); return q <= 19 && q >= 10 }, C.black); for (const e of [-5, 23]) round(m, x+e, -141, 10, 10, 5, C.black) }
  }
  return { l: pt(L, -36, 0), r: pt(Rr, 36, 0), L, R: Rr }
}
const sin = (t, p = 0) => Math.sin((t+p)*2*Math.PI)
const lerp = (a, b, t) => a+(b-a)*t, clamp = t => Math.min(1, Math.max(0, t)), ease = t => t*t*(3-2*t)
const keys = (t, ks) => { for (let i = 1; i < ks.length; i++) if (t <= ks[i][0]) { const [a,x] = ks[i-1], [b,y] = ks[i]; return lerp(x, y, ease((t-a)/(b-a))) } return ks.at(-1)[1] }
const ground = (y, c = C.dark) => rect(I, 0, y, 476, 6, c)

const A = {
  started: { n: 14, d: 8, f(t, i) {
    const h = keys(t, [[0,0],[.22,0],[.55,150],[.72,150],[.93,0],[1,0]]), on = t > .12 && t < .9, squash = keys(t, [[0,1],[.1,.86],[.2,1],[.88,1],[.94,.87],[1,1]]), fast = clamp(h/40)
    const g = 400; ground(g)
    oval(I, 238, g+3, 105-h*.35, 7, C.shadow)
    for (let k = 0; k < 5; k++) { const y = (k*97+476*keys(t, [[0,0],[.22,0],[.93,1],[1,1]])) % 476, x = [30,92,395,440,62][k]; round(I, x, y, 5, 5+22*fast, 2.5, C.cream) }
    const m = at(T(238+(on && h < 5 ? 3*Math.sin(i*Math.PI) : 0), g-h), S(1/squash, squash))
    for (const s of [-1, 1]) {
      if (on) { const f = (.88+.12*Math.sin(i*Math.PI))*(50+34*fast)*Math.min(1, (t-.12)/.05, (.9-t)/.05)+.1; shape(m, s*128-20, -52, s*128+20, -52+f, (x, y) => Math.abs(x-s*128) < 20*(1-(y+52)/f), C.orange); shape(m, s*128-10, -52, s*128+10, -52+f*.6, (x, y) => Math.abs(x-s*128) < 10*(1-(y+52)/(f*.6)), C.yellow) }
    }
    creature(m, { eyes: h > 30 ? 'happy' : 'open', la: -8, ra: -8 })
    for (const s of [-1, 1]) { round(m, s*128-23, -150, 46, 86, 8, C.steel); rect(m, s*128-23, -126, 46, 12, C.red); oval(m, s*128, -150, 23, 24, C.light); rect(m, s*128-16, -64, 32, 13, C.dark) }
    if (on && h < 90) for (let k = 0; k < 6; k++) { const s = k%2 ? 1 : -1, q = ((i*.17+k*.31)%1); oval(I, 238+s*(110+q*100), g-8-q*16, (10+q*12)*Math.sin(q*Math.PI)+1, (10+q*10)*Math.sin(q*Math.PI)+1, C.light) }
  } },
  thinking: { n: 18, d: 7, f(t) {
    const g = 400, x = 238, u = [0,1,2].map(k => (t+k/3)%1)
    const pos = p => { const a = p < .5, q = (a ? p : p-.5)*2, air = clamp(q/.86), s = a ? -1 : 1; return q > .86 ? [x-s*(160-16*(q-.86)/.14), 284] : [x+s*lerp(144, -160, air), 284-4*air*(1-air)*225] }
    const b = u.map(pos), top = b.reduce((a, c) => c[1] < a[1] ? c : a)
    ground(g); creature(at(T(x, g+0), S(1, 1+.015*sin(t*3))), { lx: clamp((top[0]-x+120)/240)*14-7, ly: -10, la: 14*sin(t*3), ra: -14*sin(t*3) })
    b.forEach((p, k) => { oval(I, p[0], p[1]-22, 23, 23, [C.yellow, C.blue, C.green][k]); oval(I, p[0]-7, p[1]-29, 6, 6, C.cream) })
  } },
  waiting: { n: 20, d: 11, f(t, i) {
    const g = 352, wy = 372, bob = 4*sin(t*2)
    const jump = clamp((t-.5)/.35), fish = jump > 0 && jump < 1
    const m = at(T(150, g), S(1, 1+.02*sin(t*2)))
    if (fish) { const fx = lerp(330, 455, jump), fy = wy+20-4*jump*(1-jump)*215, F = at(T(fx, fy), R(lerp(-65, 65, jump))); oval(F, 0, 0, 34, 18, C.blue); shape(F, -56, -20, -26, 20, (x, y) => Math.abs(y) < (-26-x)*.7, C.blue); oval(F, 17, -5, 4.5, 4.5, C.black); rect(F, -8, 5, 20, 5, C.foam) }
    const h = creature(m, { eyes: 'slit', ra: -12 })
    const tip = [388, 168+bob*.4]; line(h.r[0]-26, h.r[1]+12, tip[0], tip[1], 10, C.wood2); line(tip[0], tip[1], 388, wy-14+bob, 3, C.cream)
    rect(I, 0, wy, 476, 104, C.deep); for (let k = 0; k < 6; k++) round(I, ((k*92+i*4.6)%552)-60, wy+18+(k%3)*24, 44, 6, 3, C.blue); rect(I, 0, wy, 476, 6, C.foam)
    oval(I, 388, wy-4+bob, 14, 14, C.cream); shape(I, 374, wy-18+bob, 402, wy-4+bob, (x, y) => Math.hypot(x-388, y-(wy-4+bob)) < 14, C.red)
    for (const q of [jump < .2 && fish ? 330 : 0, jump > .85 && fish ? 455 : 0]) if (q) for (const s of [-1, 0, 1]) round(at(T(q+s*18, wy-16), R(s*35)), -4, -14, 8, 20, 4, C.foam)
    rect(I, 0, g, 300, 20, C.wood2); rect(I, 0, g+20, 300, 8, C.wood3); for (const x of [40, 145, 262]) rect(I, x, g+28, 22, 100, C.wood)
    for (let k = 0; k < 3; k++) { const q = (t*2+k/3)%1, s = (.6+q*.9)*Math.min(1, q*6, (1-q)*6)+.01, x = 238+q*55, y = 165-q*95, Zm = at(T(x, y), S(s)); rect(Zm, 0, 0, 24, 6, C.blue); rect(Zm, 0, 20, 24, 6, C.blue); line(21, 4, 4, 22, 7, C.blue, Zm) }
  } },
  writing: { n: 10, d: 8, f(t) {
    const hit = .44, g = 335, a = t < .3 ? lerp(-60, -76, ease(t/.3)) : t < hit ? -76*(1-((t-.3)/(hit-.3))**2) : t < .6 ? 0 : lerp(0, -60, ease((t-.6)/.4))
    const q = clamp((t-hit)/.2), spark = t >= hit && q < 1, kick = spark ? 3*Math.sin(q*Math.PI*3)*(1-q) : 0
    ground(g); const h = creature(at(T(178, g), S(1, 1-.03*(spark ? 1-q : 0))), { eyes: t > .38 && t < .66 ? 'slit' : 'open', lx: 9, ly: a < -40 ? -4 : 4, ra: a*.3 })
    const X = 394, top = g-60+kick
    round(I, X-45, top, 90, 60-kick, 6, C.wood); round(I, X-45, top, 90, 13, 6, C.wood2); round(I, X-32, g-33, 38, 5, 2.5, C.wood3); round(I, X, g-17, 34, 5, 2.5, C.wood3)
    rect(I, X-4, top-22, 8, 22, C.light); round(I, X-11, top-25, 22, 6, 3, C.cream)
    const H = at(T(...h.r), R(a)), l = X-(178+134)
    round(H, -18, -7, l+18, 14, 7, C.wood2); round(H, l-13, -25, 26, 50, 3, C.steel); for (const s of [-1, 1]) round(H, l-17, s*25-7, 34, 14, 4, C.light)
    if (spark) for (const s of [-1, 1]) for (const [k, an] of [[0, 100], [1, 62], [2, 28]]) round(at(T(X, top-22), R(s*an)), -4, -34-q*(26+k*4), 8, 22*(1-q)+4, 4, k === 1 ? C.yellow : C.cream)
  } },
  reading: { n: 16, d: 9, f(t) {
    const g = 390, k = (1-Math.cos(t*2*Math.PI))/2, ly = lerp(190, 335, k), lx = 385+26*sin(t*2)
    ground(g); const P = [[0,70,C.blue],[16,86,C.green],[16,54,C.yellow],[32,74,C.red],[16,64,C.blue],[0,48,C.green],[0,90,C.yellow],[16,60,C.red]]
    round(I, 322, 150, 132, 240, 6, C.cream); rect(I, 322, 150, 132, 14, C.light)
    P.forEach(([x, w, c], j) => round(I, 336+x, 182+j*25, w, 10, 5, c))
    const a = lerp(-26, 22, k), h = creature(at(T(160, g)), { lx: 10, ly: lerp(-8, 12, k), ra: a })
    line(h.r[0]-14, h.r[1], lx, ly, 17, C.wood); oval(I, lx, ly, 52, 52, C.steel); oval(I, lx, ly, 42, 42, C.foam)
    P.forEach(([x, w, c], j) => { const y = ly+(182+j*25+5-ly)*1.7, x0 = lx+(336+x-lx)*1.7; shape(I, x0, y-9, x0+w*1.7, y+9, (X, Y) => Math.hypot(X-lx, Y-ly) < 42, c) })
    round(at(T(lx-20, ly-22), R(-45)), -12, -4, 24, 8, 4, C.cream)
  } },
  running: { n: 8, d: 6, f(t, i) {
    const g = 362, b = Math.abs(sin(t))*16, L = 34*sin(t)
    round(I, 40, g, 396, 30, 8, C.steel); rect(I, 40, g, 396, 9, C.dark); for (let k = 0; k < 6; k++) { const x = 40+((k*66-i*16.5+396)%396); rect(I, x, g, Math.min(22, 436-x), 9, C.light) }
    oval(I, 56, g+30, 15, 15, C.dark); oval(I, 420, g+30, 15, 15, C.dark)
    line(418, g, 432, 190, 15, C.steel); round(at(T(430, 186), R(12)), -36, -26, 62, 44, 8, C.dark); rect(at(T(430, 186), R(12)), -28, -18, 46, 26, i%4 < 2 ? C.green : C.yellow)
    creature(at(T(222, g-b), R(5)), { legs: [L, -L, L, -L], la: 26*sin(t), ra: 26*sin(t), lx: 7 })
    for (let k = 0; k < 3; k++) { const q = (t+k/3)%1; oval(I, 112-q*70, 180-50*q+110*q*q+k*6, 8*Math.sin(q*Math.PI)+.5, 11*Math.sin(q*Math.PI)+.5, C.blue); { const u = (t+k*.37)%1; round(I, 60-u*70, 225+k*36, 52*Math.sin(u*Math.PI)+7, 7, 3.5, C.cream) } }
  } },
  web: { n: 16, d: 8, f(t) {
    const wave = x => 335+34*Math.sin((x/476-t)*2*Math.PI)+(x-238)*-.10, sx = 238, y = wave(sx), a = Math.atan2(wave(sx+60)-wave(sx-60), 120)*180/Math.PI
    const fill = (dy, c, f = wave) => shape(I, 0, 200, 476, 476, (x, Y) => Y > f(x)+dy, c)
    oval(I, 400, 82, 36, 36, C.yellow); fill(-16, C.print, x => 318+22*Math.sin((x/238-t)*2*Math.PI))
    const m = at(T(sx, y-16), R(a*.9))
    creature(at(m, T(0, -10), R(4*sin(t*1)), S(.92)), { eyes: 'happy', la: 16+14*sin(t*2), ra: -16+14*sin(t*2), legs: [6,0,0,-6] })
    oval(m, 0, 0, 178, 15, C.yellow); round(m, -120, -4, 240, 7, 3.5, C.red)
    fill(4, C.foam); fill(18, C.blue); fill(52, C.deep)
    for (let k = 0; k < 6; k++) { const q = (t*2+k/6)%1, x = sx-165-q*58+(k%3)*12; oval(I, x, wave(x)-q*95+70*q*q-k*3, 10*Math.sin(q*Math.PI)+.5, 10*Math.sin(q*Math.PI)+.5, C.foam) }
  } },
  agents: { n: 12, d: 7, f(t, i) {
    const g = 410, top = g-78
    ground(g); for (let k = 0; k < 5; k++) rect(I, ((k*112-i*(112/12)*1+560)%560)-50, g+18, 42, 6, C.dark)
    const bump = 6*Math.abs(sin(t)), h = creature(at(T(238, top-bump), R(3*sin(t))), { eyes: 'happy', ra: -42, la: 10*sin(t) })
    line(h.r[0], h.r[1]+24, h.r[0]+16, h.r[1]-112, 9, C.wood2); const fx = h.r[0]+15, fy = h.r[1]-110
    shape(I, fx, fy-10, fx+80, fy+62, (x, y) => { const o = 6*Math.sin((x-fx)/80*6-t*12.57); return y > fy+o && y < fy+46+o && x < fx+72 }, C.yellow)
    ;[100, 238, 376].forEach((x, k) => { const p = k*.25, L = 30*sin(t, p); creature(at(T(x, g-5*Math.abs(sin(t, p))), S(.40)), { legs: [L, -L, L, -L], la: -75, ra: -75, lx: 8 }) })
  } },
  planning: { n: 20, d: 9, f(t) {
    const g = 395, pts = [[-52,42],[-60,-34],[-28,2],[0,-50],[28,2],[60,-34],[52,42],[-52,42]], m = at(T(372, 222), R(3))
    line(330, 290, 312, g, 13, C.wood); line(414, 290, 434, g, 13, C.wood); ground(g)
    round(m, -90, -92, 180, 176, 6, C.wood2); rect(m, -80, -82, 160, 156, C.print)
    for (let k = 1; k < 5; k++) { rect(m, -80+k*32, -82, 2, 156, C.blue); rect(m, -80, -82+k*31, 160, 2, C.blue) }
    const len = pts.slice(1).map((p, j) => Math.hypot(p[0]-pts[j][0], p[1]-pts[j][1])), tot = len.reduce((a, b) => a+b), done = clamp(t/.72)
    let left = done*tot, tip = pts[0]
    for (let j = 0; j < len.length && left > 0; j++) { const q = Math.min(1, left/len[j]), e = [lerp(pts[j][0], pts[j+1][0], q), lerp(pts[j][1], pts[j+1][1], q)]; line(...pts[j], ...e, 10, done === 1 ? C.yellow : C.cream, m); tip = e; left -= len[j] }
    const fin = done === 1, up = keys(t, [[0,0],[.72,0],[.79,1],[.93,1],[1,0]]), w = pt(m, ...tip)
    const hop = fin ? 14*Math.abs(Math.sin((t-.72)/.28*2*Math.PI)) : 0
    const h = creature(at(T(150, g-hop)), { eyes: fin ? 'happy' : 'open', lx: 9, ly: fin ? 0 : (tip[1])*.12, ra: lerp(tip[1]*.35-8, -50, up) })
    const e = [lerp(w[0], h.r[0]+40, up), lerp(w[1], h.r[1]-62, up)], an = Math.atan2(e[1]-h.r[1], e[0]-h.r[0])*180/Math.PI, l = Math.hypot(e[0]-h.r[0], e[1]-h.r[1]), Q = at(T(...h.r), R(an))
    rect(Q, -24, -10, l, 20, C.yellow); rect(Q, -36, -10, 14, 20, C.red); shape(Q, l-24, -10, l, 10, (x, y) => Math.abs(y) < (l-x)*.42, C.wood2); shape(Q, l-9, -5, l, 5, (x, y) => Math.abs(y) < (l-x)*.42, C.black)
  } },
  skill: { n: 20, d: 8, f(t, i) {
    const g = 405, up = keys(t, [[0,0],[.15,0],[.4,1],[.72,1],[.9,0],[1,0]]), sq = keys(t, [[0,1],[.15,.84],[.38,1.03],[.5,1],[.75,1],[.9,.86],[1,1]]), sh = up > .97 ? 2.5*Math.sin(i*Math.PI) : 0
    ground(g); const y = lerp(g-100*sq, g-236, up), b = at(T(238+sh, y), R(sh*.5))
    const P = () => { rect(b, -205, -6, 410, 12, C.light); for (const s of [-1, 1]) { round(b, s*207-13, -42, 24, 84, 6, C.steel); round(b, s*178-16, -62, 32, 124, 8, C.red); round(b, s*178-8, -50, 7, 100, 3.5, C.orange) } }
    if (up > .5) P()
    creature(at(T(238, g), S(1/Math.sqrt(sq), sq)), { eyes: up > .97 ? 'happy' : 'slit', la: lerp(0, -82, up), ra: lerp(0, -82, up), reach: 78*up, legs: [(1-sq)*60, 0, 0, -(1-sq)*60] })
    if (up <= .5) P()
    if (up > .97) for (const s of [-1, 1]) for (const k of [0, 1]) round(at(T(238+s*(50+k*42), y-36-k*-4), R(s*(16+k*18))), -5, -24, 10, 26, 5, C.cream)
    if (t > .9 || t < .05) for (const s of [-1, 1]) oval(I, 238+s*190, g-6, 24, 10, C.light)
  } },
  tools: { n: 16, d: 8, f(t, i) {
    const g = 395, back = t > .6, w = back ? keys((t-.6)/.4, [[0,34],[1,-34]]) : keys(t/.6, [[0,-34],[1,34]]), turn = back ? 45 : (w+34)/68*45, cx = 372, cy = 262
    const gear = (x, y, r, a, c, teeth) => { for (let k = 0; k < teeth; k++) round(at(T(x, y), R(a+k*360/teeth)), -11, -r-17, 22, 34, 5, c); oval(I, x, y, r, r, c) }
    ground(g); rect(I, cx-16, cy, 32, g-cy, C.dark); rect(I, cx-50, g-16, 100, 16, C.dark)
    gear(cx+40, cy-118, 30, -turn*2+11, C.yellow, 4*2); oval(I, cx+40, cy-118, 11, 11, C.bg)
    gear(cx, cy, 62, turn, C.steel, 8); oval(I, cx, cy, 46, 46, C.light); for (let k = 0; k < 8; k++) oval(at(T(cx, cy), R(turn+22.5+k*45)), 37, 0, 5, 5, C.dark)
    const len = 128, a = w*.55, hx = cx-len*Math.cos(a*Math.PI/180), hy = cy-len*Math.sin(-a*Math.PI/180)
    const ra = clamp((hy-280)/100+.5)*60-30
    creature(at(T(132, g), S(.9)), { eyes: back ? 'open' : 'slit', lx: 9, ra })
    const Q = at(T(cx, cy), R(-a)); round(Q, -len, -11, len, 22, 11, C.orange); oval(Q, 0, 0, 30, 30, C.orange); for (const q of [0, 45]) rect(at(T(cx, cy), R(turn+q)), -14, -14, 28, 28, C.dark)
    if (!back) for (const k of [0, 1, 2]) round(at(T(cx, cy), R(20+k*22)), 86, -4, 14, 8, 4, C.cream)
  } },
}

const base = new Uint8Array(M*M*3); for (let o = 0; o < base.length; o++) base[o] = C.bg[o%3]
function render(f, t, i) {
  buf = base.slice()
  f(t, i)
  const out = new Uint32Array(N*N)
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { let r = 0, g = 0, b = 0; for (let j = 0; j < SS; j++) for (let k = 0; k < SS; k++) { const o = ((y*SS+j)*M+x*SS+k)*3; r += buf[o]; g += buf[o+1]; b += buf[o+2] } const q = v => Math.round(v/SS/SS); out[y*N+x] = q(r)<<16|q(g)<<8|q(b) }
  return out
}
function lzw(px, m) {
  const clear = 1<<m, out = []; let bits = 0, n = 0, size = m+1, next = clear+2, t = new Map()
  const put = c => { bits |= c<<n; n += size; while (n >= 8) { out.push(bits&255); bits >>>= 8; n -= 8 } }
  put(clear); let w = px[0]
  for (let i = 1; i < px.length; i++) { const k = w*256+px[i], h = t.get(k); if (h !== undefined) { w = h; continue } put(w); if (next < 4096) { t.set(k, next++); if (next-1 === 1<<size) size++ } else { put(clear); t = new Map(); next = clear+2; size = m+1 } w = px[i] }
  put(w); put(clear+1); if (n) out.push(bits&255); return out
}
function gif(frames, d) {
  const cnt = new Map(); for (const f of frames) for (const c of f) cnt.set(c, (cnt.get(c) ?? 0)+1)
  const pal = [...cnt].sort((a, b) => b[1]-a[1]).slice(0, 255).map(e => e[0]), idx = new Map(pal.map((c, i) => [c, i])), D = (a, b) => ((a>>16)-(b>>16))**2+((a>>8&255)-(b>>8&255))**2+((a&255)-(b&255))**2
  for (const c of cnt.keys()) if (!idx.has(c)) { let b = 0; pal.forEach((p, i) => { if (D(c, p) < D(c, pal[b])) b = i }); idx.set(c, b) }
  while (pal.length < 256) pal.push(0)
  const o = [...Buffer.from('GIF89a'), N&255, N>>8, N&255, N>>8, 0xf7, 0, 0, ...pal.flatMap(c => [c>>16, c>>8&255, c&255]), 0x21, 0xff, 11, ...Buffer.from('NETSCAPE2.0'), 3, 1, 0, 0, 0]
  let prev // later frames: unchanged pixels are transparent (index 255)
  for (const f of frames) { const cur = Uint8Array.from(f, c => idx.get(c)), px = prev ? cur.map((c, i) => c === prev[i] ? 255 : c) : cur; prev = cur
    o.push(0x21, 0xf9, 4, 5, d&255, d>>8, 255, 0, 0x2c, 0, 0, 0, 0, N&255, N>>8, N&255, N>>8, 0, 8); const z = lzw(px, 8); for (let i = 0; i < z.length; i += 255) { const b = z.slice(i, i+255); o.push(b.length); for (const v of b) o.push(v) } o.push(0) }
  o.push(0x3b); return Uint8Array.from(o)
}
function png(path, w, h, px) {
  const raw = Buffer.alloc(h*(w*3+1)); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const c = px(x, y), o = y*(w*3+1)+1+x*3; raw[o] = c>>16; raw[o+1] = c>>8&255; raw[o+2] = c&255 }
  const ch = (t, b) => { const q = Buffer.concat([Buffer.from(t), b]), l = Buffer.alloc(4), r = Buffer.alloc(4); l.writeUInt32BE(b.length); r.writeUInt32BE(zlib.crc32(q)); return Buffer.concat([l, q, r]) }
  const hd = Buffer.alloc(13); hd.writeUInt32BE(w); hd.writeUInt32BE(h, 4); hd[8] = 8; hd[9] = 2
  writeFileSync(path, Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]), ch('IHDR', hd), ch('IDAT', zlib.deflateSync(raw)), ch('IEND', Buffer.alloc(0))]))
}
const [dir, ...only] = process.argv.slice(2), rows = []
for (const [name, a] of Object.entries(A)) {
  if (only.length && !only.includes(name)) continue
  const n = Math.round(a.n*a.d/DELAY), fr = Array.from({ length: n }, (_, j) => render(a.f, j/n, j/n*a.n)), g = gif(fr, DELAY); writeFileSync(`${dir}/${name}.gif`, g)
  rows.push(Array.from({ length: 6 }, (_, k) => fr[Math.floor(k*n/6)])); console.log(name, n, 'frames', g.length, 'bytes')
}
if (process.env.SHEET) png(process.env.SHEET, 6*N/2, rows.length*N/2, (x, y) => { const X = x*2, Y = y*2; return rows[Math.min(rows.length-1, Y/N|0)][Math.min(5, X/N|0)][(Y%N)*N+X%N] })
