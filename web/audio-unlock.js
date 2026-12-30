// Browsers start every AudioContext suspended until the page gets a
// user gesture. The game's audio backend makes its context at startup,
// so remember each one and resume them all on the first tap, click or key.
(function () {
  var contexts = [];
  ["AudioContext", "webkitAudioContext"].forEach(function (name) {
    var Original = window[name];
    if (!Original) return;
    var Tracked = function () {
      var ctx = new (Function.prototype.bind.apply(Original, [null].concat([].slice.call(arguments))))();
      contexts.push(ctx);
      return ctx;
    };
    Tracked.prototype = Original.prototype;
    window[name] = Tracked;
  });
  // iOS: play through the speaker even with the silent switch on.
  try { if (navigator.audioSession) navigator.audioSession.type = "playback"; } catch (e) {}
  function resume() {
    contexts.forEach(function (ctx) {
      if (ctx.state !== "running") ctx.resume();
    });
  }
  ["pointerdown", "pointerup", "touchend", "mousedown", "keydown"].forEach(function (ev) {
    window.addEventListener(ev, resume, { capture: true });
  });
})();
