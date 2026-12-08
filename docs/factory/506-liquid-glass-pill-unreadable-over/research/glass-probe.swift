// #506 native-glass probe: what the pill's NSGlassEffectView (DarkAqua) looks like over a white window, and how the
// pill's text colours read on it. Needs macOS 26+, a display and Screen Recording for the terminal.
// Run: swift docs/factory/506-liquid-glass-pill-unreadable-over/research/glass-probe.swift [clear|regular]
import AppKit

let style = CommandLine.arguments.dropFirst().first ?? "clear"
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let frame = NSRect(x: 200, y: 200, width: 300, height: 120)
let w = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
w.backgroundColor = .white
w.level = .floating
let glass = NSGlassEffectView(frame: NSRect(x: 50, y: 40, width: 200, height: 40))
glass.style = style == "regular" ? .regular : .clear
glass.appearance = NSAppearance(named: .darkAqua) // as look.rs `glass()` sets it on the pill
glass.cornerRadius = 20
w.contentView!.addSubview(glass)
w.orderFrontRegardless()

func lum(_ c: [Double]) -> Double {
  let k: [Double] = [0.2126, 0.7152, 0.0722]
  var sum = 0.0
  for i in 0..<3 {
    let v: Double = c[i] / 255
    let lin: Double = v <= 0.03928 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4)
    sum += k[i] * lin
  }
  return sum
}
func ratio(_ a: [Double], _ b: [Double]) -> Double { let (x, y) = (lum(a), lum(b)); return (max(x, y) + 0.05) / (min(x, y) + 0.05) }

DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) {
  let top = NSScreen.screens[0].frame.height - frame.minY - 80 // the glass's top edge, top-left origin
  let out = NSTemporaryDirectory() + "glass-probe.png"
  let p = Process()
  p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
  p.arguments = ["-x", "-R\(Int(frame.minX) + 50),\(Int(top)),200,40", out]
  try! p.run(); p.waitUntilExit()
  guard let rep = NSBitmapImageRep(data: (try? Data(contentsOf: URL(fileURLWithPath: out))) ?? Data()),
        let c = rep.colorAt(x: rep.pixelsWide / 2, y: rep.pixelsHigh / 2)?.usingColorSpace(.sRGB) else { print("capture failed (Screen Recording?)"); exit(2) }
  let back: [Double] = [c.redComponent, c.greenComponent, c.blueComponent].map { Double($0 * 255).rounded() }
  let fg: [Double] = [245, 245, 247] // --hud-fg
  var fg2: [Double] = [] // --hud-2: --hud-fg at .72 over the glass
  for i in 0..<3 { fg2.append(0.72 * fg[i] + 0.28 * back[i]) }
  print(String(format: "%@ glass over white: rgb(%.0f,%.0f,%.0f); --hud-fg %.2f:1, --hud-2 %.2f:1", style, back[0], back[1], back[2], ratio(fg, back), ratio(fg2, back)))
  exit(ratio(fg, back) >= 4.5 ? 0 : 1)
}
app.run()
