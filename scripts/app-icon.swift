import AppKit
import SwiftUI

// why: the app icon's source. It draws Musette's flame, the mark the site and the menu bar use, on a dark tile
// on the macOS icon grid: an 824-point tile with continuous corners in a 1024-point canvas. Run it with a folder
// and it writes AppIcon.png and AppIcon.iconset there; docs/agents/ASSETS.md has the steps.
let flameD = "M13 3C13 7 14 6.686 14 10C14 13.314 11.314 16 8 16C4.686 16 2 13.314 2 10C2 5.5 7 5 6 0C9.5 0 9.5 5 10 7.5C10 5.5 11.5 3.5 13 3Z"
let coreD = "M11 10.958V11.429C11 12.849 9.657 14 8 14C6.343 14 5 12.849 5 11.429C5 10.175 5.845 8.68 6.436 7.787C6.661 7.449 7.16 7.539 7.284 7.926C7.507 8.619 7.837 9.579 8.192 10.372C8.364 10.756 8.779 10.966 9.185 10.858C9.608 10.745 9.956 10.607 10.289 10.478C10.705 10.316 11 10.512 11 10.958Z"

func path(_ d: String) -> CGPath {
    let p = CGMutablePath()
    var tokens: [String] = []
    var number = ""
    for ch in d {
        if ch.isLetter {
            if !number.isEmpty { tokens.append(number); number = "" }
            tokens.append(String(ch))
        } else if ch == " " || ch == "," {
            if !number.isEmpty { tokens.append(number); number = "" }
        } else {
            number.append(ch)
        }
    }
    if !number.isEmpty { tokens.append(number) }
    var i = 0
    var cmd = ""
    var cur = CGPoint.zero
    func next() -> CGFloat { defer { i += 1 }; return CGFloat(Double(tokens[i])!) }
    while i < tokens.count {
        if tokens[i].first!.isLetter { cmd = tokens[i]; i += 1 }
        switch cmd {
        case "M": cur = CGPoint(x: next(), y: next()); p.move(to: cur)
        case "C":
            let a = CGPoint(x: next(), y: next()), b = CGPoint(x: next(), y: next())
            cur = CGPoint(x: next(), y: next()); p.addCurve(to: cur, control1: a, control2: b)
        case "V": cur.y = next(); p.addLine(to: cur)
        case "H": cur.x = next(); p.addLine(to: cur)
        case "Z": p.closeSubpath()
        default: fatalError("unknown path command \(cmd)")
        }
    }
    return p
}

func rgb(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255, alpha: alpha)
}

let space = CGColorSpace(name: CGColorSpace.sRGB)!
func gradient(_ stops: [(CGFloat, CGColor)]) -> CGGradient {
    CGGradient(colorsSpace: space, colors: stops.map { $0.1 } as CFArray, locations: stops.map { $0.0 })!
}

func squircle(_ rect: CGRect, _ radius: CGFloat) -> CGPath {
    RoundedRectangle(cornerRadius: radius, style: .continuous).path(in: rect).cgPath
}

func render(_ pixels: Int) -> CGImage {
    let ctx = CGContext(data: nil, width: pixels, height: pixels, bitsPerComponent: 8, bytesPerRow: 0, space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let s = CGFloat(pixels) / 1024
    ctx.translateBy(x: 0, y: CGFloat(pixels))
    ctx.scaleBy(x: s, y: -s)
    ctx.interpolationQuality = .high

    let tileRect = CGRect(x: 100, y: 100, width: 824, height: 824)
    let tile = squircle(tileRect, 185.4)

    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -12 * s), blur: 28 * s, color: rgb(0x000000, 0.28))
    ctx.addPath(tile); ctx.setFillColor(rgb(0x1A1A1D)); ctx.fillPath()
    ctx.restoreGState()

    ctx.saveGState()
    ctx.addPath(tile); ctx.clip()
    ctx.drawLinearGradient(gradient([(0, rgb(0x303036)), (1, rgb(0x0F0F11))]), start: CGPoint(x: 0, y: 100), end: CGPoint(x: 0, y: 924), options: [])
    ctx.drawRadialGradient(gradient([(0, rgb(0xFF6369, 0.30)), (0.6, rgb(0xFF6369, 0.08)), (1, rgb(0xFF6369, 0))]), startCenter: CGPoint(x: 512, y: 560), startRadius: 0, endCenter: CGPoint(x: 512, y: 560), endRadius: 330, options: [])
    ctx.restoreGState()

    ctx.saveGState()
    ctx.addPath(squircle(tileRect.insetBy(dx: 2, dy: 2), 183.4))
    ctx.setLineWidth(4); ctx.replacePathWithStrokedPath(); ctx.clip()
    ctx.drawLinearGradient(gradient([(0, rgb(0xFFFFFF, 0.22)), (0.35, rgb(0xFFFFFF, 0.04)), (1, rgb(0xFFFFFF, 0.02))]), start: CGPoint(x: 0, y: 100), end: CGPoint(x: 0, y: 924), options: [])
    ctx.restoreGState()

    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -10 * s), blur: 28 * s, color: rgb(0x000000, 0.35))
    ctx.beginTransparencyLayer(auxiliaryInfo: nil)
    ctx.translateBy(x: 264, y: 250); ctx.scaleBy(x: 31, y: 31)
    ctx.saveGState()
    ctx.addPath(path(flameD)); ctx.clip()
    ctx.drawLinearGradient(gradient([(0, rgb(0xFF7A7F)), (1, rgb(0xFF565D))]), start: CGPoint(x: 0, y: 0), end: CGPoint(x: 0, y: 16), options: [])
    ctx.restoreGState()
    ctx.saveGState()
    ctx.addPath(path(coreD)); ctx.clip()
    ctx.drawLinearGradient(gradient([(0, rgb(0xFFD25E)), (1, rgb(0xFFBB2E))]), start: CGPoint(x: 0, y: 7.5), end: CGPoint(x: 0, y: 14), options: [])
    ctx.restoreGState()
    ctx.endTransparencyLayer()
    ctx.restoreGState()

    return ctx.makeImage()!
}

func write(_ image: CGImage, _ url: URL) {
    let rep = NSBitmapImageRep(cgImage: image)
    try! rep.representation(using: .png, properties: [:])!.write(to: url)
}

let out = URL(fileURLWithPath: CommandLine.arguments[1])
let iconset = out.appendingPathComponent("AppIcon.iconset")
try! FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
write(render(1024), out.appendingPathComponent("AppIcon.png"))
for (points, scale) in [(16, 1), (16, 2), (32, 1), (32, 2), (128, 1), (128, 2), (256, 1), (256, 2), (512, 1), (512, 2)] {
    let name = scale == 1 ? "icon_\(points)x\(points).png" : "icon_\(points)x\(points)@2x.png"
    write(render(points * scale), iconset.appendingPathComponent(name))
}
