// 绝对屏幕坐标点击（CoreGraphics），绕过 System Events 的 `click at` 坐标系问题。
// 用法: osascript -l JavaScript click-at.js X Y
// 说明: 需要辅助功能权限（终端 / osascript），但不需要 System Events 的 tell process 上下文。
// 注意: 显式发送“移动→按下→抬起”，并在按下/抬起之间留 80ms。
//       之前 down/up 背靠背发送时，键盘事件后的第一次点击会被 WebView 吞掉。
ObjC.import('CoreGraphics');
ObjC.import('Foundation');
var args = $.NSProcessInfo.processInfo.arguments;
var x = Number(args.objectAtIndex(4).js);
var y = Number(args.objectAtIndex(5).js);
var src = $.CGEventSourceCreate($.kCGEventSourceStateHIDSystemState);
var pt = $.CGPointMake(x, y);

var move = $.CGEventCreateMouseEvent(src, $.kCGEventMouseMoved, pt, $.kCGMouseButtonLeft);
$.CGEventPost($.kCGHIDEventTap, move);
$.NSThread.sleepForTimeInterval(0.08);

var down = $.CGEventCreateMouseEvent(src, $.kCGEventLeftMouseDown, pt, $.kCGMouseButtonLeft);
$.CGEventSetIntegerValueField(down, $.kCGMouseEventClickState, 1);
$.CGEventPost($.kCGHIDEventTap, down);
$.NSThread.sleepForTimeInterval(0.08);

var up = $.CGEventCreateMouseEvent(src, $.kCGEventLeftMouseUp, pt, $.kCGMouseButtonLeft);
$.CGEventSetIntegerValueField(up, $.kCGMouseEventClickState, 1);
$.CGEventPost($.kCGHIDEventTap, up);
'ok';
