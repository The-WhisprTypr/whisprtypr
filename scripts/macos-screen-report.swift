// Lists the visible windows and the text on a screenshot, so a CI log shows what a user would see.
import AppKit
import Vision

let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
let windows = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] ?? []
for window in windows {
    let owner = window[kCGWindowOwnerName as String] as? String ?? "?"
    let bounds = window[kCGWindowBounds as String] as? [String: Double] ?? [:]
    let width = Int(bounds["Width"] ?? 0)
    let height = Int(bounds["Height"] ?? 0)
    // Skip menu bar items.
    if height > 60 { print("WINDOW \(owner) \(width)x\(height)") }
}

if CommandLine.arguments.count > 1,
    let image = NSImage(contentsOfFile: CommandLine.arguments[1]),
    let cgImage = image.cgImage(forProposedRect: nil, context: nil, hints: nil)
{
    let request = VNRecognizeTextRequest()
    try? VNImageRequestHandler(cgImage: cgImage).perform([request])
    for line in request.results ?? [] {
        if let text = line.topCandidates(1).first?.string { print("TEXT \(text)") }
    }
}
