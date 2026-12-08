// #506 hand check: the pill as look.rs draws it (transparent window, Clear NSGlassEffectView, DarkAqua) with the
// page's new fill (.63 + frost*.27) and the pill's words, over separate backdrop windows. Screenshots + contrast.
import AppKit
let outDir = CommandLine.arguments[1]
let wallpaper = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : ""
let app = NSApplication.shared; app.setActivationPolicy(.accessory)
let scr = NSScreen.screens[0].frame
let back = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 700, height: 260), styleMask: .borderless, backing: .buffered, defer: false)
back.level = .floating
let pill = NSWindow(contentRect: NSRect(x: 150, y: 190, width: 600, height: 80), styleMask: .borderless, backing: .buffered, defer: false)
pill.isOpaque = false; pill.backgroundColor = .clear; pill.level = .statusBar; pill.hasShadow = false
let root = NSView(frame: NSRect(x: 0, y: 0, width: 600, height: 80)); pill.contentView = root
let g = NSGlassEffectView(frame: NSRect(x: 100, y: 20, width: 400, height: 40))
g.style = .clear; g.appearance = NSAppearance(named: .darkAqua); g.cornerRadius = 20
root.addSubview(g)
let fill = NSView(frame: g.frame); fill.wantsLayer = true; fill.layer!.cornerRadius = 20; root.addSubview(fill)
func label(_ s: String, _ x: CGFloat, _ c: NSColor, bold: Bool = false) { let t = NSTextField(labelWithString: s); t.font = bold ? .boldSystemFont(ofSize: 13) : .systemFont(ofSize: 13); t.textColor = c; t.frame.origin = NSPoint(x: x, y: 31); t.sizeToFit(); root.addSubview(t) }
let fg = NSColor(srgbRed: 245/255, green: 245/255, blue: 247/255, alpha: 1)
let dot = NSView(frame: NSRect(x: 118, y: 36, width: 8, height: 8)); dot.wantsLayer = true; dot.layer!.backgroundColor = NSColor.systemGreen.cgColor; dot.layer!.cornerRadius = 4; root.addSubview(dot)
label("Meeting detected", 134, fg, bold: true); label("Call in Chrome", 262, fg.withAlphaComponent(0.72))
let btn = NSView(frame: NSRect(x: 370, y: 26, width: 96, height: 28)); btn.wantsLayer = true; btn.layer!.backgroundColor = fg.cgColor; btn.layer!.cornerRadius = 14; root.addSubview(btn)
label("Start notes", 382, NSColor(srgbRed: 28/255, green: 28/255, blue: 30/255, alpha: 1))
func lum(_ c: [Double]) -> Double { zip(c, [0.2126, 0.7152, 0.0722]).map { v, k in let x = v / 255; return k * (x <= 0.03928 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4)) }.reduce(0, +) }
func ratio(_ a: [Double], _ b: [Double]) -> Double { let (x, y) = (lum(a), lum(b)); return (max(x, y) + 0.05) / (min(x, y) + 0.05) }
// Backdrops: plain colours, a light "web page" (white with grey text bars), and the wallpaper photo.
func page(_ base: NSColor) -> NSView { let v = NSView(frame: back.contentView!.bounds); v.wantsLayer = true; v.layer!.backgroundColor = base.cgColor
  for i in 0..<9 { let bar = NSView(frame: NSRect(x: 40, y: 20 + i * 26, width: 620 - (i * 37) % 200, height: 10)); bar.wantsLayer = true; bar.layer!.backgroundColor = NSColor(white: 0.25, alpha: 1).cgColor; v.addSubview(bar) }
  return v }
var cases: [(String, () -> NSView)] = [
  ("white", { let v = NSView(); v.wantsLayer = true; v.layer!.backgroundColor = NSColor.white.cgColor; return v }),
  ("webpage", { page(.white) }),
  ("lightgrey", { let v = NSView(); v.wantsLayer = true; v.layer!.backgroundColor = NSColor(white: 0.85, alpha: 1).cgColor; return v }),
  ("yellow", { let v = NSView(); v.wantsLayer = true; v.layer!.backgroundColor = NSColor(srgbRed: 1, green: 0.95, blue: 0.4, alpha: 1).cgColor; return v }),
  ("dark", { let v = NSView(); v.wantsLayer = true; v.layer!.backgroundColor = NSColor(white: 0.1, alpha: 1).cgColor; return v }),
]
if !wallpaper.isEmpty, let img = NSImage(contentsOfFile: wallpaper) { cases.append(("photo", { let v = NSImageView(image: img); v.imageScaling = .scaleAxesIndependently; return v })) }
let frosts: [Double] = [0, 0.5, 1]
var jobs: [(String, () -> NSView, Double)] = []
for c in cases { for f in frosts { jobs.append((c.0, c.1, f)) } }
back.orderFrontRegardless(); pill.orderFrontRegardless()
func run(_ i: Int) {
  if i == jobs.count { exit(0) }
  let (name, make, f) = jobs[i]
  let v = make(); v.frame = back.contentView!.bounds; back.contentView!.subviews.forEach { $0.removeFromSuperview() }; back.contentView!.addSubview(v)
  let a = 0.63 + f * 0.27
  fill.layer!.backgroundColor = NSColor(srgbRed: 28/255, green: 28/255, blue: 30/255, alpha: a).cgColor
  DispatchQueue.main.asyncAfter(deadline: .now() + 0.8) {
    let top = Int(scr.height - pill.frame.minY - 60)
    let out = "\(outDir)/pill-\(name)-frost\(Int(f * 100)).png"
    let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    p.arguments = ["-x", "-R\(Int(pill.frame.minX) + 100),\(top),400,40", out]; try! p.run(); p.waitUntilExit()
    // Sample the pill behind the words: a column right of the label, between words.
    if let rep = NSBitmapImageRep(data: (try? Data(contentsOf: URL(fileURLWithPath: out))) ?? Data()) {
      let sx = rep.pixelsWide * 255 / 400, s = rep.pixelsWide / 400
      var worst: [Double] = [0, 0, 0]; var wl = -1.0
      for y in stride(from: 2 * s, to: rep.pixelsHigh - 2 * s, by: s) { if let c = rep.colorAt(x: sx, y: y)?.usingColorSpace(.sRGB) { let b = [c.redComponent, c.greenComponent, c.blueComponent].map { Double($0) * 255 }; let l = lum(b); if l > wl { wl = l; worst = b } } }
      let main = ratio([245, 245, 247], worst)
      let grey = ratio((0..<3).map { 0.72 * [245.0, 245, 247][$0] + 0.28 * worst[$0] }, worst)
      print(String(format: "%-9@ frost %3d (fill %.3f): pill behind words rgb(%.0f,%.0f,%.0f)  main %.2f:1  grey %.2f:1  %@", name, Int(f * 100), a, worst[0], worst[1], worst[2], main, grey, main >= 4.5 && grey >= 3 ? "ok" : "LOW"))
    }
    run(i + 1)
  }
}
DispatchQueue.main.asyncAfter(deadline: .now() + 1) { run(0) }
app.run()
