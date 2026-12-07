// 只读：输出 ENote 无障碍树摘要，用于判断 ☰ 菜单 / Add 项是否可访问。
// 用法: osascript -l JavaScript inspect-ax.js
var se = Application('System Events');
var proc = null;
var candidates = [];
try {
  var procs = se.processes();
  for (var i = 0; i < procs.length; i++) {
    var nm = '';
    try { nm = procs[i].name(); } catch (e) {}
    if (nm.toLowerCase() === 'enote') { proc = procs[i]; candidates.push(nm); }
  }
} catch (e) {}
var out = [];
out.push('processes matched: ' + JSON.stringify(candidates));
if (!proc) {
  out.push('ENote process NOT FOUND');
  out.join('\n');
} else {
  function walk(el, depth) {
    if (depth > 14 || out.length > 600) return;
    var nm = '', val = '', role = '', sub = '', pos = '', size = '';
    try { nm = el.name(); } catch (e) {}
    try { val = el.value(); } catch (e) {}
    try { role = el.role(); } catch (e) {}
    try { sub = el.subrole(); } catch (e) {}
    try { pos = el.position().join(','); } catch (e) {}
    try { size = el.size().join(','); } catch (e) {}
    var label = (nm || val || '').toString().replace(/\n/g, ' ').slice(0, 70);
    out.push('  '.repeat(depth) + role + (sub ? '/' + sub : '') +
      (label ? ' | ' + label : '') + (pos ? ' @' + pos + ' ' + size : ''));
    var kids = [];
    try { kids = el.uiElements(); } catch (e) {}
    for (var j = 0; j < kids.length; j++) walk(kids[j], depth + 1);
  }
  try {
    var wins = proc.windows();
    out.push('windows=' + wins.length);
    for (var w = 0; w < wins.length; w++) {
      try { out.push('window ' + w + ' AXMinimized=' + wins[w].attribute('AXMinimized').value()); } catch (e) {}
      walk(wins[w], 0);
    }
  } catch (e) { out.push('ERR windows: ' + e); }
  try {
    var bars = proc.menuBars();
    out.push('menuBars=' + bars.length);
    for (var b = 0; b < bars.length; b++) walk(bars[b], 0);
  } catch (e) {}
  out.join('\n');
}
