// 检查 ENote 的无障碍树里是否存在指定标题文本（用于确认对话框已打开）。
// 用法: osascript -l JavaScript check-dialog.js "Add Tag"
// 输出: 1 = 找到，0 = 未找到。
// Tauri/WebView 的对话框未必是独立 window/sheet，故递归匹配 static text 的 value。
var target = $.NSProcessInfo.processInfo.arguments.objectAtIndex(4).js;
var se = Application('System Events');
var proc = null;
try {
  var procs = se.processes();
  for (var i = 0; i < procs.length; i++) {
    var nm = '';
    try { nm = procs[i].name(); } catch (e) {}
    if (nm.toLowerCase() === 'enote') { proc = procs[i]; break; }
  }
} catch (e) {}
var found = false;

function walk(el, depth) {
  if (found || depth > 14) return;
  var nm = '', val = '', role = '';
  try { nm = el.name(); } catch (e) {}
  try { val = el.value(); } catch (e) {}
  try { role = el.role(); } catch (e) {}
  if (nm === target || val === target || (role === 'AXStaticText' && val === target)) {
    found = true;
    return;
  }
  var kids = [];
  try { kids = el.uiElements(); } catch (e) {}
  for (var j = 0; j < kids.length; j++) walk(kids[j], depth + 1);
}

if (proc) {
  try {
    var wins = proc.windows();
    for (var w = 0; w < wins.length && !found; w++) walk(wins[w], 0);
  } catch (e) {}
}
found ? '1' : '0';
