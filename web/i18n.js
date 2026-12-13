// Translations for every page (tablet WebView 79, so ES5). Served at /i18n.js by src/i18n.rs, which prepends
// window.LANG ("es", "en"…) and window.I18N: key ("mixer.title") -> text (i18n/<lang>.json, gaps filled from es.json).
// Load it after the page's markup and before its script: it replaces keys in the static text right away
// (text nodes and the attributes below) and leaves t("key") for strings built in JS. An unknown key shows as is.
(function () {
  var D = window.I18N || {}, ATTRS = ["aria-label", "aria-description", "title", "placeholder", "data-hint"];
  function has(k) { return Object.prototype.hasOwnProperty.call(D, k); }

  // t("mixer.volume", name) -> "Volume of …"
  function t(s) {
    var r = has(s) ? D[s] : s, a = arguments;
    return r.replace(/\{(\d)\}/g, function (m, i) { return a[+i + 1]; });
  }
  window.t = t;

  function translate(root) {
    var w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null, false), n, k, i, j, v;
    while ((n = w.nextNode())) {
      k = n.nodeValue.trim();
      if (k && has(k)) n.nodeValue = n.nodeValue.replace(k, function () { return D[k]; });
    }
    var els = root.querySelectorAll("*");
    for (i = 0; i < els.length; i++) for (j = 0; j < ATTRS.length; j++) {
      v = els[i].getAttribute(ATTRS[j]);
      if (v && has(v)) els[i].setAttribute(ATTRS[j], D[v]);
    }
  }
  window.translate = translate;

  document.documentElement.lang = window.LANG || "es";
  document.title = t(document.title);
  translate(document.body || document);
})();
