-- 探测 ENote SetupWizard 的无障碍元素（名称 + 坐标）
-- 用法: osascript -l JavaScript scripts/demo/dump-ui.applescript
-- 输出: role | name | position | size，便于按控件名驱动 UI

var se = Application('System Events');
var proc = se.processes.byName('ENote');
var lines = [];

function dump(el, depth) {
  if (depth > 14 || lines.length > 400) return;
  var role = '', name = '', desc = '', pos = [], sz = [];
  try { role = el.role(); } catch (e) {}
  try { name = el.name(); } catch (e) {}
  try { desc = el.description(); } catch (e) {}
  try { pos = el.position(); } catch (e) {}
  try { sz = el.size(); } catch (e) {}
  if (role && role !== '?' && name && name.trim() !== '') {
    lines.push(depth + ' | ' + role + ' | ' + name + ' | ' + JSON.stringify(pos) + ' | ' + JSON.stringify(sz));
  }
  var kids = [];
  try { kids = el.uiElements(); } catch (e) {}
  for (var i = 0; i < kids.length; i++) dump(kids[i], depth + 1);
}

dump(proc, 0);
lines.join('\n');
