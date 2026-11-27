import AppKit

let root = URL(fileURLWithPath: CommandLine.arguments[1])
let sources = root.appendingPathComponent("Resources/IconSources")
let output = root.appendingPathComponent("Resources")

func cgImage(_ url: URL) -> CGImage {
    let image = NSImage(contentsOf: url)!
    var rect = CGRect(origin: .zero, size: image.size)
    return image.cgImage(forProposedRect: &rect, context: nil, hints: nil)!
}

func render(_ image: CGImage, crop: CGRect, size: CGSize, background: CGColor? = nil) -> CGImage {
    let ctx = CGContext(data: nil, width: Int(size.width), height: Int(size.height), bitsPerComponent: 8, bytesPerRow: 0,
                        space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.interpolationQuality = .high
    if let background {
        ctx.setFillColor(background)
        ctx.fill(CGRect(origin: .zero, size: size))
    }
    ctx.draw(image.cropping(to: crop)!, in: CGRect(origin: .zero, size: size))
    return ctx.makeImage()!
}

func writePNG(_ image: CGImage, to url: URL) {
    let data = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])!
    try! data.write(to: url)
}

func alphaBounds(_ image: CGImage) -> CGRect {
    let w = image.width, h = image.height
    var pixels = [UInt8](repeating: 0, count: w * h * 4)
    let ctx = CGContext(data: &pixels, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
    var minX = w, minY = h, maxX = 0, maxY = 0
    for y in 0..<h { for x in 0..<w where pixels[(y * w + x) * 4 + 3] > 8 {
        minX = min(minX, x); maxX = max(maxX, x); minY = min(minY, y); maxY = max(maxY, y)
    } }
    return CGRect(x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1)
}

// Ícone do app: o macOS aplica a própria máscara e põe arte com margem dentro de uma caixa cinza,
// então recorta só o quadrado roxo (sem sombra) e preenche os cantos arredondados com a cor da borda.
let app = cgImage(sources.appendingPathComponent("app-icon.webp"))
let appCrop = CGRect(x: 172, y: 187, width: 905, height: 905)
let appBackground = CGColor(srgbRed: 40 / 255, green: 38 / 255, blue: 61 / 255, alpha: 1)
let iconset = root.appendingPathComponent("build.noindex/AppIcon.iconset")
try? FileManager.default.removeItem(at: iconset)
try! FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let px = base * scale
        let name = scale == 1 ? "icon_\(base)x\(base).png" : "icon_\(base)x\(base)@2x.png"
        writePNG(render(app, crop: appCrop, size: CGSize(width: px, height: px), background: appBackground),
                 to: iconset.appendingPathComponent(name))
    }
}

// Ícone da barra de menus: silhueta recortada justa, 18pt de altura.
let menubar = cgImage(sources.appendingPathComponent("menubar-icon.png"))
let bounds = alphaBounds(menubar)
for scale in [1, 2] {
    let height = 18 * scale
    let width = Int((bounds.width / bounds.height * CGFloat(height)).rounded())
    let name = scale == 1 ? "MenuBarIcon.png" : "MenuBarIcon@2x.png"
    writePNG(render(menubar, crop: bounds, size: CGSize(width: width, height: height)), to: output.appendingPathComponent(name))
}
