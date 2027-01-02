// What a game's page shows before the game can draw: something bouncing while
// it loads, and if it can't start or it stops, a face with a big button to try
// again and one to the front page. Made for children who can't read: the small
// print at the bottom is for the grown-up who is asked for help.
//
// Needs nothing from the game, so it still works when the game doesn't.
(function () {
  var css =
    "#kit-load{position:fixed;inset:0;z-index:9;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:5vmin;background:inherit;transition:opacity .3s;touch-action:manipulation;-webkit-user-select:none;user-select:none}" +
    "#kit-load.done{opacity:0;pointer-events:none}" +
    "#kit-load svg{display:block;overflow:visible}" +
    "#kit-load .face{width:34vmin}" +
    // Only transforms move: they carry on while the game keeps the page busy.
    "#kit-load .hop{transform-box:fill-box;transform-origin:bottom;animation:kit-hop 1.2s infinite}" +
    "#kit-load .b{animation-delay:.15s}#kit-load .c{animation-delay:.3s}" +
    "@keyframes kit-hop{0%,60%,100%{transform:none}12%{transform:scaleY(.85)}35%{transform:translateY(-34px)}52%{transform:scaleY(.92)}}" +
    "#kit-load nav{display:flex;gap:6vmin}" +
    "#kit-load button{width:max(88px,20vmin);height:max(88px,20vmin);padding:0;border:0;background:none;-webkit-tap-highlight-color:transparent}" +
    "#kit-load button:active{transform:scale(.92)}" +
    "#kit-load .again{animation:kit-beat 1.6s ease-in-out infinite}" +
    "@keyframes kit-beat{50%{transform:scale(1.08)}}" +
    "#kit-load p{position:absolute;bottom:0;left:0;right:0;max-height:26%;overflow:auto;margin:0;padding:8px 16px max(8px,env(safe-area-inset-bottom));font:12px/1.35 system-ui,sans-serif;color:#1e1e32;opacity:.6;text-align:center;overflow-wrap:anywhere;-webkit-user-select:text;user-select:text}" +
    "@media (prefers-reduced-motion:reduce){#kit-load *{animation:none!important}}";

  function block(cls, x, y, fill, line) {
    return '<g class="hop ' + cls + '"><rect x="' + x + '" y="' + y + '" width="56" height="56" rx="12" fill="' + fill + '" stroke="' + line + '" stroke-width="5"/>' +
      '<circle cx="' + (x + 18) + '" cy="' + (y + 24) + '" r="8" fill="#fff"/><circle cx="' + (x + 38) + '" cy="' + (y + 24) + '" r="8" fill="#fff"/>' +
      '<circle cx="' + (x + 20) + '" cy="' + (y + 25) + '" r="4" fill="#1e1e32"/><circle cx="' + (x + 36) + '" cy="' + (y + 25) + '" r="4" fill="#1e1e32"/>' +
      '<path d="M' + (x + 19) + " " + (y + 39) + 'q9 8 18 0" fill="none" stroke="#1e1e32" stroke-width="4" stroke-linecap="round"/></g>';
  }
  var loading =
    '<svg class="face" viewBox="0 0 216 100" role="img" aria-label="Loading">' +
    block("a", 5, 40, "#e8262b", "#a21a1e") + block("b", 80, 40, "#f7931e", "#ad6715") + block("c", 155, 40, "#ffd21f", "#b39316") +
    "</svg>";
  // A dizzy face looking at stars: something went wrong, but nothing sad or scary.
  var dizzy =
    '<svg class="face" viewBox="0 0 120 120" role="img" aria-label="Oops"><circle cx="60" cy="62" r="50" fill="#ed5c80" stroke="#cc4069" stroke-width="6"/>' +
    '<circle cx="42" cy="54" r="13" fill="#fff"/><circle cx="78" cy="54" r="13" fill="#fff"/><circle cx="38" cy="49" r="6.5" fill="#1e1e32"/><circle cx="82" cy="49" r="6.5" fill="#1e1e32"/>' +
    '<path d="M42 82q9-9 18 0t18 0" fill="none" stroke="#1e1e32" stroke-width="5" stroke-linecap="round"/>' +
    '<path d="M18 16l4 9 9 2-7 6 2 9-8-5-8 5 2-9-7-6 9-2zM100 8l3 7 7 1-5 5 1 7-6-4-6 4 1-7-5-5 7-1z" fill="#ffd21f" stroke="#b39316" stroke-width="2"/></svg>';
  var again =
    '<button class="again" aria-label="Try again"><svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="31" fill="#3db54a"/>' +
    '<path d="M46 32a14 14 0 1 1-5-10.7" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round"/><path d="M47 12v14H33z" fill="#fff"/></svg></button>';
  var home =
    '<button class="home" aria-label="Other games"><svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="31" fill="#2f8be6"/>' +
    '<path d="M32 15L13 32h6v16h10V37h6v11h10V32h6z" fill="#fff" stroke="#fff" stroke-width="2" stroke-linejoin="round"/></svg></button>';

  var style = document.createElement("style");
  style.textContent = css;
  document.head.appendChild(style);
  var cover = document.createElement("div");
  cover.id = "kit-load";
  cover.innerHTML = loading;
  var failed = false;
  // A game served by itself, at the root, has no front page to go to.
  var inSite = location.pathname.split("/").length > 2;

  function show() {
    cover.className = "";
    if (!cover.parentNode) document.body.appendChild(cover);
  }
  function fail(why) {
    // The first thing to go wrong is the cause: later ones follow from it.
    if (failed) return;
    failed = true;
    cover.innerHTML = dizzy + "<nav>" + again + (inSite ? home : "") + "</nav><p></p>";
    cover.querySelector("p").textContent = why + " | " + navigator.userAgent;
    cover.querySelector(".again").onclick = function () { location.reload(); };
    if (inSite) cover.querySelector(".home").onclick = function () { location.href = "../"; };
    if (document.body) show();
  }
  function describe(e) {
    return e && e.message ? e.name + ": " + e.message : String(e);
  }

  // The game logs why before it stops, and what stops it says nothing, so keep
  // the first things it logs. It stops in two ways: a panic, which ends in a
  // RuntimeError, and a graphics error, after which Bevy quits without a word
  // and leaves the page empty.
  var logged = "";
  ["log", "error"].forEach(function (name) {
    var original = console[name];
    console[name] = function () {
      original.apply(console, arguments);
      var text = String(arguments[0]);
      var isError = text.indexOf("%cERROR") === 0;
      if (!isError && text.indexOf("panicked at") < 0) return;
      // Leave out the stack, the styling, and where in the code it was logged.
      text = text.split("\n\nStack:")[0].replace(/^%cERROR%c [^%]*%c/, "").replace(/\s*log\.\w+ = [^;]*;/g, "").trim();
      if (isError && text.indexOf("Quitting the application") === 0) fail(logged || text);
      else if (logged.length < 1500) logged += (logged && " / ") + text.slice(0, 900);
    };
  });
  function stopped(e) {
    // Anything else thrown isn't the game stopping: winit throws to leave its
    // start function, for one.
    if (e instanceof WebAssembly.RuntimeError) fail(logged || describe(e));
  }
  addEventListener("error", function (e) { stopped(e.error); });
  addEventListener("unhandledrejection", function (e) { stopped(e.reason); });
  addEventListener("TrunkApplicationStartupFailed", function (e) { fail(logged || describe(e.detail.error)); });
  // The browser took the graphics away, as tablets short of memory do. The
  // event doesn't bubble, so catch it on its way down.
  addEventListener("webglcontextlost", function () { fail("WebGL context lost"); }, true);

  addEventListener("TrunkApplicationStarted", function () {
    // Starting takes the game a few frames, so wait until it has drawn.
    var frames = 0;
    (function wait() {
      if (failed) return;
      if (++frames < 5 || !document.querySelector("canvas")) return requestAnimationFrame(wait);
      cover.className = "done";
      setTimeout(function () { if (!failed) cover.remove(); }, 400);
    })();
  });
  if (document.body) show();
  else addEventListener("DOMContentLoaded", show);
})();
