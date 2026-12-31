/*
 * Tiny stand-alone runtime for the Crake design screens.
 *
 * Each screen is an HTML file with an <x-dc> template ({{holes}}, <sc-for>,
 * <sc-if>, onClick="{{fn}}") and a <script type="text/x-dc"> that defines
 * `class Component extends DCLogic`. This file renders that template in a
 * plain browser, with no build step and no dependencies.
 *
 * Props: defaults come from the script's data-props. Override any of them in
 * the URL, e.g. tray-panel.html?dark=true
 */
/* What a switch looked like before a press, and its slide from there. */
var switchMotion = (function () {
  'use strict';

  // A switch's knob slides and its track turns from where they are, as the
  // app's do (panel/mod.rs, `switch`: about 150 ms, no overshoot).
  var SLIDES_MS = 150;

  function switches() {
    var seen = {};
    document.querySelectorAll('x-dc [role=switch]').forEach(function (el) {
      seen[el.getAttribute('aria-label')] = {
        knob: el.firstElementChild.getBoundingClientRect().left,
        track: getComputedStyle(el).backgroundColor
      };
    });
    return seen;
  }

  function slide(was) {
    document.querySelectorAll('x-dc [role=switch]').forEach(function (el) {
      var from = was[el.getAttribute('aria-label')];
      if (!from) return;
      var moved = from.knob - el.firstElementChild.getBoundingClientRect().left;
      var track = getComputedStyle(el).backgroundColor;
      var how = { duration: SLIDES_MS, easing: 'cubic-bezier(.2, .8, .2, 1)' };
      if (moved) el.firstElementChild.animate({ transform: ['translateX(' + moved + 'px)', 'none'] }, how);
      if (track !== from.track) el.animate({ backgroundColor: [from.track, track] }, how);
    });
  }

  return { seen: switches, slide: slide };
})();

(function () {
  'use strict';

  var render = null;

  function DCLogic(props) {
    this.props = props || {};
    this.state = {};
  }
  DCLogic.prototype.setState = function (patch) {
    if (typeof patch === 'function') patch = patch(this.state, this.props);
    this.state = Object.assign({}, this.state, patch);
    show();
  };
  DCLogic.prototype.forceUpdate = function () { if (render) render(); };
  window.DCLogic = DCLogic;

  // A press that changes what's there cross-fades, as the app does
  // (.practices/docs/ui/behaviour.md, "A change you can see moves"). A
  // selection, typed text and reduced motion change at once.
  var SELECTS = '[role=tab], [role=radio], [role=option], [role=checkbox], [role=switch], [aria-pressed], [aria-current]';
  var FADES_MS = 200;
  var pressed = null;

  function show() {
    var selects = !pressed || pressed.closest(SELECTS);
    var still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    var was = still ? {} : switchMotion.seen();
    if (selects || still) render();
    else crossFade();
    switchMotion.slide(was);
  }

  // What was there stays drawn underneath until what takes its place has
  // faded in over it.
  function crossFade() {
    var host = document.querySelector('x-dc');
    var leaving = Array.prototype.slice.call(host.children);
    var widths = leaving.map(function (el) { return el.getBoundingClientRect().width; });
    render();
    var fades = Array.prototype.map.call(host.children, function (el) {
      return el.animate({ opacity: [0, 1] }, { duration: FADES_MS, easing: 'ease-out' }).finished;
    });
    host.style.position = 'relative';
    leaving.forEach(function (el, i) {
      el.setAttribute('aria-hidden', 'true');
      Object.assign(el.style, { position: 'absolute', top: 0, left: 0, width: widths[i] + 'px', pointerEvents: 'none' });
    });
    host.prepend.apply(host, leaving);
    Promise.allSettled(fades).then(function () { leaving.forEach(function (el) { el.remove(); }); });
  }

  var WHOLE = /^\s*\{\{([^}]+)\}\}\s*$/;

  function lookup(path, scopes) {
    path = path.trim();
    if (path === 'true') return true;
    if (path === 'false') return false;
    if (path === 'null') return null;
    if (/^-?\d+(\.\d+)?$/.test(path)) return Number(path);
    var parts = path.split('.');
    for (var i = scopes.length - 1; i >= 0; i--) {
      var s = scopes[i];
      if (s != null && Object.prototype.hasOwnProperty.call(s, parts[0])) {
        var v = s;
        for (var j = 0; j < parts.length; j++) {
          if (v == null) return undefined;
          v = v[parts[j]];
        }
        return v;
      }
    }
    return undefined;
  }

  function interp(str, scopes) {
    return str.replace(/\{\{([^}]+)\}\}/g, function (_, p) {
      var v = lookup(p, scopes);
      return v == null ? '' : String(v);
    });
  }

  function eventName(attr, el) {
    var name = attr.slice(2).toLowerCase();
    // React-style onChange on text fields fires on every keystroke.
    if (name === 'change' && el.localName === 'input' && !/^(checkbox|radio)$/.test(el.type)) return 'input';
    return name;
  }

  function build(node, scopes, parent) {
    if (node.nodeType === 3) {
      parent.appendChild(document.createTextNode(interp(node.nodeValue, scopes)));
      return;
    }
    if (node.nodeType !== 1) return;
    var tag = node.localName;

    if (tag === 'sc-for') {
      var lm = (node.getAttribute('list') || '').match(WHOLE);
      var list = (lm && lookup(lm[1], scopes)) || [];
      var as = node.getAttribute('as') || 'item';
      list.forEach(function (item, i) {
        var scope = { $index: i };
        scope[as] = item;
        node.childNodes.forEach(function (c) { build(c, scopes.concat([scope]), parent); });
      });
      return;
    }
    if (tag === 'sc-if') {
      var vm = (node.getAttribute('value') || '').match(WHOLE);
      if (vm && lookup(vm[1], scopes)) node.childNodes.forEach(function (c) { build(c, scopes, parent); });
      return;
    }

    var el = document.createElementNS(node.namespaceURI, node.localName);
    var valueProp = null;
    Array.prototype.forEach.call(node.attributes, function (a) {
      if (a.name.indexOf('hint-') === 0) return;
      var m = a.value.match(WHOLE);
      if (/^on[a-z]+$/i.test(a.name) && m) {
        var fn = lookup(m[1], scopes);
        if (typeof fn === 'function') el.addEventListener(eventName(a.name, el), function (event) {
          pressed = event.type === 'click' ? el : null;
          fn(event);
        });
        return;
      }
      var v = interp(a.value, scopes);
      if (a.name === 'value' && (tag === 'input' || tag === 'textarea')) valueProp = v;
      el.setAttribute(a.name, v);
    });
    node.childNodes.forEach(function (c) { build(c, scopes, el); });
    if (valueProp !== null) el.value = valueProp;
    parent.appendChild(el);
  }

  function boot() {
    var host = document.querySelector('x-dc');
    var script = document.querySelector('script[data-dc-script]');
    if (!host || !script) return;

    var helmet = host.querySelector('helmet');
    if (helmet) {
      Array.prototype.slice.call(helmet.children).forEach(function (n) { document.head.appendChild(n); });
      helmet.remove();
    }

    var template = document.createDocumentFragment();
    while (host.firstChild) template.appendChild(host.firstChild);
    host.style.display = 'block';

    var defs = {};
    try { defs = JSON.parse(script.getAttribute('data-props') || '{}'); } catch (e) { /* no props */ }
    var props = {};
    Object.keys(defs).forEach(function (k) {
      if (k.charAt(0) !== '$' && defs[k] && 'default' in defs[k]) props[k] = defs[k].default;
    });
    new URLSearchParams(location.search).forEach(function (v, k) {
      props[k] = v === 'true' ? true : v === 'false' ? false : (v !== '' && !isNaN(+v) ? +v : v);
    });

    var Component = new Function('DCLogic', script.textContent + '\nreturn Component;')(DCLogic);
    var inst = new Component(props);
    if (!inst.state) inst.state = {};
    var mounted = false;

    render = function () {
      var active = document.activeElement;
      var focusId = active && active.id;
      var selStart = null, selEnd = null;
      try { selStart = active.selectionStart; selEnd = active.selectionEnd; } catch (e) { /* not a text field */ }

      var vals = inst.renderVals ? inst.renderVals() : {};
      var out = document.createDocumentFragment();
      template.childNodes.forEach(function (n) { build(n, [vals], out); });
      host.replaceChildren(out);

      if (focusId) {
        var again = document.getElementById(focusId);
        if (again) {
          again.focus();
          try { if (selStart !== null) again.setSelectionRange(selStart, selEnd); } catch (e) { /* ignore */ }
        }
      }
      if (!mounted) {
        mounted = true;
        if (inst.componentDidMount) inst.componentDidMount();
      }
    };
    render();
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
