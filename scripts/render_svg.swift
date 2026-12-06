// Rasterizes an SVG to PNGs with WebKit, keeping alpha.
//
//     swift scripts/render_svg.swift in.svg out.png:SIZE [out2.png:SIZE ...]
//
// Each output is SIZE x SIZE device pixels, rendered from the vectors at that size (not scaled
// down from a larger bitmap). Needs nothing beyond the macOS toolchain.

import AppKit
import WebKit

struct Job {
    let path: String
    let size: Int
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("render_svg: \(message)\n".utf8))
    exit(1)
}

let args = CommandLine.arguments
guard args.count >= 3 else { fail("usage: render_svg.swift in.svg out.png:SIZE ...") }
guard let source = try? String(contentsOfFile: args[1], encoding: .utf8) else { fail("cannot read \(args[1])") }
guard let start = source.range(of: "<svg") else { fail("no <svg> element in \(args[1])") }
let svg = String(source[start.lowerBound...])

let jobs: [Job] = args.dropFirst(2).map { arg in
    guard let colon = arg.lastIndex(of: ":"), let size = Int(arg[arg.index(after: colon)...]), size > 0 else {
        fail("bad output '\(arg)', expected path:SIZE")
    }
    return Job(path: String(arg[..<colon]), size: size)
}

final class Renderer: NSObject, WKNavigationDelegate {
    let web = WKWebView(frame: NSRect(x: 0, y: 0, width: 64, height: 64))
    let svg: String
    var queue: [Job]
    var scale: CGFloat = 1  // device pixels per point in snapshots, measured on the first job

    init(svg: String, jobs: [Job]) {
        self.svg = svg
        queue = jobs
        super.init()
        web.navigationDelegate = self
        web.setValue(false, forKey: "drawsBackground")
    }

    func next() {
        guard let job = queue.first else { exit(0) }
        let points = CGFloat(job.size) / scale
        web.frame = NSRect(x: 0, y: 0, width: points, height: points)
        let html = """
            <!doctype html><html><head><style>
            html, body { margin: 0; padding: 0; background: transparent; overflow: hidden; }
            svg { display: block; width: \(points)px; height: \(points)px; }
            </style></head><body>\(svg)</body></html>
            """
        web.loadHTMLString(html, baseURL: nil)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        // Give WebKit one more turn to paint before the snapshot.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { self.snapshot() }
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        fail("load failed: \(error.localizedDescription)")
    }

    func snapshot() {
        let job = queue[0]
        let config = WKSnapshotConfiguration()
        config.rect = web.bounds
        web.takeSnapshot(with: config) { image, error in
            guard let image, let cg = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else {
                fail("snapshot failed: \(error?.localizedDescription ?? "no image")")
            }
            if cg.width != job.size {
                // Snapshots come back at the display's scale: adjust the layout size and redo.
                let measured = CGFloat(cg.width) / self.web.bounds.width
                guard measured != self.scale else { fail("cannot render \(job.size) px, got \(cg.width) px") }
                self.scale = measured
                self.next()
                return
            }
            let rep = NSBitmapImageRep(cgImage: cg)
            rep.size = NSSize(width: job.size, height: job.size)
            guard let png = rep.representation(using: .png, properties: [:]) else { fail("cannot encode PNG") }
            do {
                try png.write(to: URL(fileURLWithPath: job.path))
            } catch {
                fail("cannot write \(job.path): \(error.localizedDescription)")
            }
            self.queue.removeFirst()
            self.next()
        }
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let renderer = Renderer(svg: svg, jobs: jobs)
renderer.next()
app.run()
