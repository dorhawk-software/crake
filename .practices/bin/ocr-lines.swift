// check-cutoff's reading half: the lines of text macOS's own text recognition (Vision) reads in
// each picture, one per line as "file<TAB>text".
//
//   swift ocr-lines.swift LANGUAGE shot1.png shot2.png …
//
// LANGUAGE ("cs", "es-MX") is read first, English second. Language correction is off: it
// would "repair" a cut-off word into a whole one. A picture it can't read fails the run.
import AppKit
import Foundation
import Vision

let arguments = Array(CommandLine.arguments.dropFirst())
guard let language = arguments.first, arguments.count > 1 else {
    FileHandle.standardError.write(Data("usage: swift ocr-lines.swift LANGUAGE PICTURE...\n".utf8))
    exit(2)
}

/// The recognition languages Vision has for LANGUAGE ("cs" finds "cs-CZ"), then English.
func languages(for request: VNRecognizeTextRequest) -> [String] {
    let supported = (try? request.supportedRecognitionLanguages()) ?? []
    let base = String(language.split(separator: "-").first ?? "")
    let wanted = supported.filter { $0 == language || $0.split(separator: "-").first.map(String.init) == base }
    return wanted + ["en-US"].filter { !wanted.contains($0) }
}

for path in arguments.dropFirst() {
    guard let image = NSImage(contentsOfFile: path),
          let picture = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else {
        FileHandle.standardError.write(Data("ocr-lines: can't read the picture \(path)\n".utf8))
        exit(2)
    }
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.recognitionLanguages = languages(for: request)
    request.usesLanguageCorrection = false
    do {
        try VNImageRequestHandler(cgImage: picture).perform([request])
    } catch {
        FileHandle.standardError.write(Data("ocr-lines: text recognition failed on \(path): \(error)\n".utf8))
        exit(2)
    }
    let name = (path as NSString).lastPathComponent
    for line in request.results ?? [] {
        if let text = line.topCandidates(1).first?.string { print("\(name)\t\(text)") }
    }
}
