window.__qa = { events: [], frames: [] };
(() => {
  const now = () => +(performance.now() / 1000).toFixed(3);
  const push = e => window.__qa.events.push([now(), ...e]);
  const C = window.AudioContext;
  const cb = C.prototype.createBuffer;
  C.prototype.createBuffer = function (ch, len, rate) { push(['buffer', len]); return cb.call(this, ch, len, rate); };
  const AB = AudioBufferSourceNode.prototype;
  const start = AB.start;
  AB.start = function (when, offset) {
    push(['start', this.buffer && this.buffer.length, +(when || 0).toFixed(3), +(offset || 0).toFixed(3), +this.context.currentTime.toFixed(3), this.loop]);
    return start.apply(this, arguments);
  };
  const stop = AudioScheduledSourceNode.prototype.stop;
  AB.stop = function (when) {
    push(['stop', this.buffer && this.buffer.length, +(when || 0).toFixed(3), +this.context.currentTime.toFixed(3)]);
    return stop.apply(this, arguments);
  };
  let last = performance.now();
  const tick = t => { window.__qa.frames.push([+(t / 1000).toFixed(3), +(t - last).toFixed(1)]); last = t; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
  addEventListener('error', e => push(['error', String(e.message)]));
  addEventListener('unhandledrejection', e => push(['rejected', String(e.reason)]));
  for (const kind of ['error', 'warn']) {
    const o = console[kind].bind(console);
    console[kind] = (...a) => { push(['console.' + kind, a.map(String).join(' ').slice(0, 300)]); o(...a); };
  }
  document.addEventListener('visibilitychange', () => push(['visibility', document.hidden]));
})();
