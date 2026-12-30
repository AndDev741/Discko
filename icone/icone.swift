// Desenha o ícone do Discko com o disco e o braço do próprio app.
// Uso (na raiz): swiftc icone/icone.swift -o build/icone && build/icone icone/disco.png icone/braco.png saida.png
import AppKit
let a = CommandLine.arguments, N = 1024
func load(_ p: String) -> CGImage { NSImage(contentsOfFile: p)!.cgImage(forProposedRect: nil, context: nil, hints: nil)! }
func rgb(_ h: Int, _ al: CGFloat = 1) -> CGColor { CGColor(srgbRed: CGFloat(h >> 16 & 255) / 255, green: CGFloat(h >> 8 & 255) / 255, blue: CGFloat(h & 255) / 255, alpha: al) }
let space = CGColorSpace(name: CGColorSpace.sRGB)!
let c = CGContext(data: nil, width: N, height: N, bitsPerComponent: 8, bytesPerRow: 0, space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
c.interpolationQuality = .high
let tile = CGRect(x: 100, y: 100, width: 824, height: 824), shape = CGPath(roundedRect: tile, cornerWidth: 186, cornerHeight: 186, transform: nil)
c.saveGState(); c.setShadow(offset: .init(width: 0, height: -12), blur: 24, color: rgb(0, 0.35)); c.addPath(shape); c.setFillColor(rgb(0xB4532A)); c.fillPath(); c.restoreGState()
c.saveGState(); c.addPath(shape); c.clip()
c.drawLinearGradient(CGGradient(colorsSpace: space, colors: [rgb(0xF2B66E), rgb(0xD9763C), rgb(0x9C3F22)] as CFArray, locations: [0, 0.5, 1])!, start: .init(x: 250, y: 924), end: .init(x: 774, y: 100), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
// disco
let o = CGPoint(x: 480, y: 484), d: CGFloat = 690
c.saveGState(); c.setShadow(offset: .init(width: 14, height: -26), blur: 50, color: rgb(0x2A0C04, 0.65))
c.draw(load(a[1]), in: CGRect(x: o.x - d / 2, y: o.y - d / 2, width: d, height: d)); c.restoreGState()
// selo colorido, sem cobrir o furo
let r = d * 0.168
c.saveGState(); c.setBlendMode(.multiply); c.setFillColor(rgb(0xF08A4B)); c.fillEllipse(in: CGRect(x: o.x - r, y: o.y - r, width: r * 2, height: r * 2)); c.restoreGState()
c.setFillColor(rgb(0x1A0E0A)); c.fillEllipse(in: CGRect(x: o.x - 11, y: o.y - 11, width: 22, height: 22))
// braço: pivô no canto de cima, agulha pousada no disco
let arm = load(a[2]), pivot = CGPoint(x: 800, y: 775), tip = CGPoint(x: 655, y: 330)
let w = hypot(tip.x - pivot.x, tip.y - pivot.y) / (483.0 / 700), h = w * CGFloat(arm.height) / CGFloat(arm.width)
c.saveGState(); c.setShadow(offset: .init(width: 12, height: -18), blur: 22, color: rgb(0, 0.6))
c.translateBy(x: pivot.x, y: pivot.y); c.rotate(by: atan2(tip.y - pivot.y, tip.x - pivot.x))
c.draw(arm, in: CGRect(x: -w * 167 / 700, y: -h / 2, width: w, height: h)); c.restoreGState()
c.addPath(shape); c.setStrokeColor(rgb(0xFFFFFF, 0.22)); c.setLineWidth(5); c.strokePath()
c.restoreGState()
try! NSBitmapImageRep(cgImage: c.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[3]))
