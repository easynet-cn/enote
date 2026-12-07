// CG 输入辅助：绕开 System Events 的辅助功能权限问题。
// 全部通过 CoreGraphics 事件实现，不依赖 System Events 的 tell process 上下文。
//
// 用法:
//   osascript -l JavaScript cg-input.js paste <text>   — 剪贴板 + Cmd+V（支持中文）
//   osascript -l JavaScript cg-input.js key <keyCode>  — 单键（如 36=Return, 48=Tab, 53=Esc）
//   osascript -l JavaScript cg-input.js cmd <keyCode>  — Cmd+键（如 45=N, 1=S, 9=V）
//   osascript -l JavaScript cg-input.js ctrlcmd <keyCode> — Ctrl+Cmd+键（如 3=F，切换全屏）
ObjC.import('CoreGraphics');
ObjC.import('AppKit');

var args = $.NSProcessInfo.processInfo.arguments;
var op = args.objectAtIndex(4).js;
var src = $.CGEventSourceCreate($.kCGEventSourceStateHIDSystemState);

function postKey(code, flags, down) {
  var ev = $.CGEventCreateKeyboardEvent(src, code, down);
  if (flags) $.CGEventSetFlags(ev, flags);
  $.CGEventPost($.kCGHIDEventTap, ev);
}
function press(code, flags) {
  postKey(code, flags, true);
  postKey(code, flags, false);
}

if (op === 'paste') {
  var text = args.objectAtIndex(5).js;
  var pb = $.NSPasteboard.generalPasteboard;
  pb.clearContents;
  pb.setStringForType($(text), $.NSPasteboardTypeString);
  press(9, $.kCGEventFlagMaskCommand); // Cmd+V
  'pasted: ' + text;
} else if (op === 'key') {
  press(Number(args.objectAtIndex(5).js), 0);
  'key';
} else if (op === 'cmd') {
  press(Number(args.objectAtIndex(5).js), $.kCGEventFlagMaskCommand);
  'cmd';
} else if (op === 'ctrlcmd') {
  press(Number(args.objectAtIndex(5).js),
    $.kCGEventFlagMaskControl | $.kCGEventFlagMaskCommand);
  'ctrlcmd';
} else {
  'unknown op: ' + op;
}
