// Vision OCR helper for demo UI verification.
// Usage: ocr <image-path>   — prints each recognized line to stdout.
// Compiled by record-demo.sh into .demo-raw/ocr (compile once per run).
import Foundation
import Vision

let args = CommandLine.arguments
guard args.count > 1 else {
    fputs("usage: ocr <image-path>\n", stderr)
    exit(2)
}

let url = URL(fileURLWithPath: args[1])
let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
// 同时传入 en-US 和 zh-Hans 会让 Vision 输出乱码；按语言分别识别。
// 由 record-demo.sh 生成的 ocr-en / ocr-zh 包装脚本通过环境变量指定。
let lang = ProcessInfo.processInfo.environment["ENOTE_OCR_LANG"] ?? "en-US"
request.recognitionLanguages = [lang]
request.usesLanguageCorrection = false

let handler = VNImageRequestHandler(url: url, options: [:])
do {
    try handler.perform([request])
} catch {
    fputs("OCR failed: \(error)\n", stderr)
    exit(1)
}

for observation in request.results ?? [] {
    if let candidate = observation.topCandidates(1).first {
        print(candidate.string)
    }
}
