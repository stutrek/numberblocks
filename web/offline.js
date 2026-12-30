// Saves the whole site for playing with no network (see sw.js), when a game is
// opened by its own address rather than from the front page. The script that
// does it is one folder up, and only there when the game is part of the site.
if ("serviceWorker" in navigator && location.pathname.split("/").length > 2)
  navigator.serviceWorker.register("../sw.js").catch(function () {});
