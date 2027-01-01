import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const payload = process.argv[2] === '-'
  ? JSON.parse(fs.readFileSync(0, 'utf8'))
  : Object.fromEntries(['src/main.js','src/config.json','src/games/dino.js'].map(p=>[p,fs.readFileSync(p,'utf8')]));

async function start(online = false) {
  let draws = 0, next = 0, networkCalls = 0, animationCalls = 0;
  const frames = new Map(), windowEvents = new Map(), docEvents = new Map();
  const stored = new Map(), calls = [], errors = [], elements = new Map();
  const makeEl = () => ({
    style: {}, textContent: '', innerHTML: '', children: [],
    appendChild(opt) { this.children.push(opt); },
    classList: { add() {}, remove() {} }
  });
  const element = id => {
    if (!elements.has(id)) elements.set(id, makeEl());
    return elements.get(id);
  };
  const title = element('title'), subtitle = element('subtitle'), layer = element('game-over-layer');
  layer.querySelector = name => name === '.go-title' ? title : subtitle;
  const canvas = element('gameCanvas');
  canvas.getContext = () => ({
    setTransform() {}, scale() {}, clearRect() { draws++; }, fillRect() {}
  });
  const document = {
    hidden: false, getElementById: element,
    createElement: makeEl, querySelector: () => subtitle,
    addEventListener: (type, listener) => docEvents.set(type, listener)
  };
  const window = {
    innerWidth: 800, innerHeight: 480, devicePixelRatio: 1,
    addEventListener: (type, listener) => windowEvents.set(type, listener),
    __TAURI__: { core: { invoke: async name => {
      calls.push(name);
      if (name === 'get_config') return JSON.parse(payload['src/config.json']);
      if (name === 'hide_window') { document.hidden = true; docEvents.get('visibilitychange')(); return; }
      throw Error('Unexpected Tauri call: '+name);
    } } }
  };
  const math = Object.create(Math); math.random = () => 0;
  const sandbox = {
    window, document, Math: math,
    console: { log(){}, warn(){}, error(...x){errors.push(x.map(String).join(' '));} },
    requestAnimationFrame(fn) { frames.set(++next, fn); return next; },
    cancelAnimationFrame(id) { frames.delete(id); },
    localStorage: { getItem: k => stored.get(k) ?? null, setItem: (k,v) => stored.set(k,String(v)) },
    fetch() { networkCalls++; throw Error('Network forbidden in this fixture'); },
    setTimeout: fn => fn()
  };
  if (online) sandbox.gsap = {
    to(el, opts) { animationCalls++; el.style.opacity = String(opts.opacity); opts.onComplete?.(); },
    fromTo() { animationCalls++; }
  };
  const context = vm.createContext(sandbox);
  const dino = new vm.SourceTextModule(payload['src/games/dino.js'],{context});
  await dino.link(() => { throw Error('Unexpected game dependency'); });
  await dino.evaluate();
  const script = new vm.Script(payload['src/main.js'], {
    filename: 'src/main.js',
    importModuleDynamically(specifier) {
      assert.equal(specifier,'./games/dino.js'); return dino;
    }
  });
  await script.runInContext(context);
  assert.deepEqual(errors, []);
  const frame = () => {
    const pending = [...frames.values()]; frames.clear();
    for (const f of pending) f();
  };
  const until = (condition, max=300) => {
    for (let i=0;i<max&&!condition();i++) frame();
    assert.ok(condition(), 'expected game state did not appear');
  };
  return {
    document, title, layer, calls, stored, frames, errors, frame, until,
    blur: () => windowEvents.get('blur')(),
    focus: () => windowEvents.get('focus')(),
    key: (key, code) => windowEvents.get('keydown')({ key, code }),
    show: () => { document.hidden=false; docEvents.get('visibilitychange')(); },
    get networkCalls(){return networkCalls;},
    get draws(){return draws;},
    get animationCalls(){return animationCalls;},
    run: source => vm.runInContext(source, context)
  };
}
const checks = [
  ['offline first launch draws game and queues exactly one frame', async () => {
    const f = await start();
    assert.ok(f.draws>0); assert.equal(f.frames.size,1); assert.equal(f.networkCalls,0);
  }],
  ['offline pause/resume/hide/show keep UI and loop in agreement', async () => {
    const f = await start();
    f.blur(); f.frame();
    assert.equal(f.title.textContent, 'PAUSED'); assert.equal(f.layer.style.opacity,'1');
    assert.equal(f.frames.size,0);
    f.focus(); assert.equal(f.layer.style.display,'none'); assert.equal(f.frames.size,1);
    f.key('h','KeyH'); assert.equal(f.calls.at(-1),'hide_window');
    f.frame(); assert.equal(f.frames.size,0);
    f.show(); assert.equal(f.frames.size,1); assert.equal(f.networkCalls,0);
  }],
  ['offline real Dino collision stops and Space restarts', async () => {
    const f = await start();
    f.until(() => f.title.textContent==='TERMINATED');
    assert.equal(f.layer.style.opacity,'1'); assert.equal(f.frames.size,0);
    f.key(' ','Space'); assert.equal(f.layer.style.display,'none');
    assert.equal(f.frames.size,1); assert.equal(f.networkCalls,0);
  }],
  ['milestone score and persistence do not depend on animation', async () => {
    const f = await start();
    f.run('currentGame.dino.isIntro = false; currentGame.score = 99; currentGame.obstacles = [{x:-100,y:0,width:30,height:30,color:"red"}]');
    f.frame();
    assert.equal(f.stored.get('dino-high-score'),'100'); assert.equal(f.frames.size,1); assert.equal(f.networkCalls,0);
  }],
  ['online GSAP still receives normal fade and motion calls', async () => {
    const f = await start(true);
    f.blur(); f.frame(); f.focus();
    f.until(() => f.title.textContent==='TERMINATED');
    f.key(' ','Space'); assert.ok(f.animationCalls>=6);
    assert.equal(f.frames.size,1); assert.equal(f.networkCalls,0);
  }]
];
let passed=0;
for (const [name,check] of checks) {
  try { await check(); passed++; console.log('PASS', name); }
  catch (error) { console.error('FAIL',name,'—',error.message); }
}
console.log(passed+'/'+checks.length);
if (passed!==checks.length) process.exitCode=1;
