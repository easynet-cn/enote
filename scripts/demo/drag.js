// CG 拖拽辅助：osascript -l JavaScript drag.js <x1> <y1> <x2> <y2>
// 通过 CoreGraphics 事件实现，不依赖辅助功能权限。
ObjC.import('CoreGraphics');
var args = $.NSProcessInfo.processInfo.arguments;
var x1 = Number(args.objectAtIndex(4).js);
var y1 = Number(args.objectAtIndex(5).js);
var x2 = Number(args.objectAtIndex(6).js);
var y2 = Number(args.objectAtIndex(7).js);
var src = $.CGEventSourceCreate($.kCGEventSourceStateHIDSystemState);

function mouseEvent(type, x, y) {
  var ev = $.CGEventCreateMouseEvent(src, type, $.CGPointMake(x, y), $.kCGMouseButtonLeft);
  $.CGEventPost($.kCGHIDEventTap, ev);
}

$.CGWarpMouseCursorPosition($.CGPointMake(x1, y1));
mouseEvent($.kCGEventLeftMouseDown, x1, y1);
var steps = 20;
for (var i = 1; i <= steps; i++) {
  var x = x1 + (x2 - x1) * i / steps;
  var y = y1 + (y2 - y1) * i / steps;
  mouseEvent($.kCGEventLeftMouseDragged, x, y);
}
mouseEvent($.kCGEventLeftMouseUp, x2, y2);
'dragged';
