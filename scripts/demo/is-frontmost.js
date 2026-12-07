// 判断 ENote 是否为前台应用（避免重复 activate 造成阻塞）。
// 用法: osascript -l JavaScript is-frontmost.js  → "yes" / "no"
ObjC.import('AppKit');
var name = $.NSWorkspace.sharedWorkspace.frontmostApplication.localizedName.js;
(name === 'ENote' || name === 'enote') ? 'yes' : 'no';
