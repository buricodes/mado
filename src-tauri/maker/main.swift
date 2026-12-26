import AppKit
import AVFoundation
import CoreImage

struct Place: Decodable { let x, y, zoom: Double }

struct Job: Decodable {
    let file, still, out, movement: String
    let isVideo: Bool
    let start, end, width, height, scale: Double
    let place: Place

    var size: CGSize { CGSize(width: width, height: height) }
    var isInTheMiddle: Bool { place.x == 0.5 && place.y == 0.5 && place.zoom == 1 }

    func frame(of wallpaper: CGSize) -> CGRect {
        let grow = max(width / wallpaper.width, height / wallpaper.height) * place.zoom
        let (w, h) = (wallpaper.width * grow, wallpaper.height * grow)
        return CGRect(x: (width - w) * place.x, y: (height - h) * place.y, width: w, height: h)
    }
}

struct Problem: Error { let text: String }

let space = CGColorSpace(name: CGColorSpace.sRGB)!
let pixelLayout = CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue

func canvas(_ size: CGSize, data: UnsafeMutableRawPointer? = nil, rowBytes: Int = 0) throws -> CGContext {
    guard let made = CGContext(data: data, width: Int(size.width), height: Int(size.height), bitsPerComponent: 8, bytesPerRow: rowBytes, space: space, bitmapInfo: pixelLayout) else { throw Problem(text: "No canvas") }
    return made
}

func picture(_ path: String, for job: Job) throws -> CGImage {
    let url = URL(fileURLWithPath: path) as CFURL
    guard let source = CGImageSourceCreateWithURL(url, nil), let facts = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
          let w = facts[kCGImagePropertyPixelWidth] as? Double, let h = facts[kCGImagePropertyPixelHeight] as? Double else { throw Problem(text: "Can't open \(path)") }
    let needed = [CGSize(width: w, height: h), CGSize(width: h, height: w)].map { job.frame(of: $0) }.map { max($0.width, $0.height) }.max()! * 1.04
    let options = [kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true, kCGImageSourceThumbnailMaxPixelSize: min(needed, 8192)] as CFDictionary
    guard let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options) else { throw Problem(text: "Can't open \(path)") }
    return image
}

func draw(_ image: CGImage, for job: Job, in context: CGContext, grow: Double = 1) {
    let place = job.frame(of: CGSize(width: image.width, height: image.height))
    let w = place.width * grow, h = place.height * grow
    context.draw(image, in: CGRect(x: place.midX - w / 2, y: job.height - place.midY - h / 2, width: w, height: h))
}

func makeStill(_ job: Job) throws {
    let context = try canvas(job.size)
    context.interpolationQuality = .high
    draw(try picture(job.still, for: job), for: job, in: context)
    guard let image = context.makeImage(), let data = NSBitmapImageRep(cgImage: image).representation(using: .jpeg, properties: [.compressionFactor: 0.92]) else { throw Problem(text: "No still") }
    try data.write(to: URL(fileURLWithPath: job.out))
}

struct Speck {
    let x, y, wave, size: Double
    let rounds: Double

    init(_ random: inout some RandomNumberGenerator, rounds: ClosedRange<Int>) {
        (x, y, wave, size) = (.random(in: 0...1, using: &random), .random(in: 0...1, using: &random), .random(in: 0...1, using: &random), .random(in: 0.4...1, using: &random))
        self.rounds = Double(Int.random(in: rounds, using: &random))
    }

    func turn(_ part: Double) -> Double { (y + rounds * part).truncatingRemainder(dividingBy: 1) }
    func pulse(_ part: Double) -> Double { 0.5 + 0.5 * sin(2 * .pi * (rounds * part + wave)) }
}

struct Movement {
    static let seconds = 16.0
    let kind: String
    let specks: [Speck]
    let dot: CGImage?

    init(_ job: Job) throws {
        kind = job.movement
        var random = SystemRandomNumberGenerator()
        let (w, h) = (job.width / job.scale, job.height / job.scale), area = w * h / (1920 * 1080)
        let (count, rounds, shape): (Double, ClosedRange<Int>, CGSize) = switch kind {
        case "snow": (380, 1...2, CGSize(width: 14, height: 14))
        case "rain": (260, Int(900 * Self.seconds / h)...Int(1200 * Self.seconds / h), CGSize(width: 1.6, height: 34))
        case "stars": (70, 2...5, CGSize(width: 8, height: 8))
        default: (0, 1...1, .zero)
        }
        specks = (0..<Int((count * area).rounded(.up))).map { _ in Speck(&random, rounds: rounds) }
        dot = count == 0 ? nil : try Self.soft(shape, scale: job.scale)
    }

    static func soft(_ size: CGSize, scale: Double) throws -> CGImage? {
        let (w, h) = (max(2, size.width * scale).rounded(.up), max(2, size.height * scale).rounded(.up))
        let context = try canvas(CGSize(width: w, height: h))
        let fade = CGGradient(colorSpace: space, colorComponents: [1, 1, 1, 1, 1, 1, 1, 0], locations: nil, count: 2)!
        context.scaleBy(x: w / 2, y: h / 2)
        context.drawRadialGradient(fade, startCenter: CGPoint(x: 1, y: 1), startRadius: 0, endCenter: CGPoint(x: 1, y: 1), endRadius: 1, options: [])
        return context.makeImage()
    }

    func draw(_ part: Double, for job: Job, in context: CGContext) {
        guard let dot else { return }
        let s = job.scale, (w, h) = (job.width, job.height)
        for speck in specks {
            let place: (x: Double, y: Double, w: Double, h: Double, alpha: Double) = switch kind {
            case "snow": (speck.x * w + sin(2 * .pi * (part + speck.wave)) * 22 * s, h + 20 * s - speck.turn(part) * (h + 40 * s), 9 * speck.size * s, 9 * speck.size * s, 0.85)
            case "rain": (speck.x * w, h + 40 * s - speck.turn(part) * (h + 80 * s), 1.6 * s, 34 * speck.size * s, 0.3)
            default: (speck.x * w, h * (0.38 + 0.62 * speck.y), 5 * speck.size * s, 5 * speck.size * s, 0.9 * speck.pulse(part))
            }
            context.setAlpha(place.alpha)
            context.draw(dot, in: CGRect(x: place.x - place.w / 2, y: place.y - place.h / 2, width: place.w, height: place.h))
        }
        context.setAlpha(1)
    }
}

struct WholePicture {
    private let painter = CIContext(options: [.workingColorSpace: space, .cacheIntermediates: false])
    private let picture: CIImage, puff: CIImage
    private let clouds: [Speck]

    init(_ image: CGImage, for job: Job) throws {
        picture = CIImage(cgImage: image)
        var random = SystemRandomNumberGenerator()
        clouds = job.movement == "mist" ? (0..<10).map { _ in Speck(&random, rounds: 1...1) } : []
        guard let soft = try Movement.soft(CGSize(width: 128, height: 80), scale: 1) else { throw Problem(text: "No mist") }
        puff = CIImage(cgImage: soft)
    }

    func draw(_ part: Double, for job: Job, into buffer: CVPixelBuffer) {
        let place = job.frame(of: picture.extent.size), grow = job.movement == "drift" ? 1.02 - 0.02 * cos(2 * .pi * part) : 1
        var scene = Self.fit(picture, x: place.midX, y: job.height - place.midY, w: place.width * grow, h: place.height * grow)
        for cloud in clouds {
            let faint = puff.applyingFilter("CIColorMatrix", parameters: Dictionary(uniqueKeysWithValues: ["inputRVector", "inputGVector", "inputBVector", "inputAVector"].enumerated().map { n, key in
                (key, CIVector(x: n == 0 ? 0.16 * cloud.pulse(part) : 0, y: n == 1 ? 0.16 * cloud.pulse(part) : 0, z: n == 2 ? 0.16 * cloud.pulse(part) : 0, w: n == 3 ? 0.16 * cloud.pulse(part) : 0))
            }))
            let x = cloud.x * job.width + sin(2 * .pi * (part + cloud.wave)) * 90 * job.scale
            scene = Self.fit(faint, x: x, y: job.height * (0.12 + 0.36 * cloud.y), w: 1100 * cloud.size * job.scale, h: 600 * cloud.size * job.scale).composited(over: scene)
        }
        painter.render(scene, to: buffer, bounds: CGRect(origin: .zero, size: job.size), colorSpace: space)
    }

    private static func fit(_ image: CIImage, x: Double, y: Double, w: Double, h: Double) -> CIImage {
        image.transformed(by: CGAffineTransform(scaleX: w / image.extent.width, y: h / image.extent.height).concatenating(CGAffineTransform(translationX: x - w / 2, y: y - h / 2)))
    }
}

func makeMovingPicture(_ job: Job) async throws {
    let image = try picture(job.file, for: job), movement = try Movement(job)
    let isStill = job.movement == "still"
    let whole = ["drift", "mist"].contains(job.movement) ? try WholePicture(image, for: job) : nil
    let base = try canvas(job.size)
    base.interpolationQuality = .high
    draw(image, for: job, in: base)

    let writer = try AVAssetWriter(outputURL: URL(fileURLWithPath: job.out), fileType: .mov)
    let input = AVAssetWriterInput(mediaType: .video, outputSettings: [
        AVVideoCodecKey: AVVideoCodecType.hevc, AVVideoWidthKey: Int(job.width), AVVideoHeightKey: Int(job.height),
        AVVideoCompressionPropertiesKey: [AVVideoAverageBitRateKey: Int(job.width * job.height * 2.4), AVVideoExpectedSourceFrameRateKey: 30],
        AVVideoColorPropertiesKey: [AVVideoColorPrimariesKey: AVVideoColorPrimaries_ITU_R_709_2, AVVideoTransferFunctionKey: AVVideoTransferFunction_ITU_R_709_2, AVVideoYCbCrMatrixKey: AVVideoYCbCrMatrix_ITU_R_709_2],
    ])
    input.expectsMediaDataInRealTime = false
    let frames = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: input, sourcePixelBufferAttributes: [
        kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA, kCVPixelBufferWidthKey as String: Int(job.width), kCVPixelBufferHeightKey as String: Int(job.height),
        kCVPixelBufferIOSurfacePropertiesKey as String: [String: String](),
    ])
    writer.add(input)
    guard writer.startWriting() else { throw writer.error ?? Problem(text: "Can't write") }
    writer.startSession(atSourceTime: .zero)

    func drawSpecks(_ part: Double, into buffer: CVPixelBuffer) throws {
        CVPixelBufferLockBaseAddress(buffer, [])
        defer { CVPixelBufferUnlockBaseAddress(buffer, []) }
        let rowBytes = CVPixelBufferGetBytesPerRow(buffer), pixels = CVPixelBufferGetBaseAddress(buffer)!
        for row in 0..<Int(job.height) { memcpy(pixels + row * rowBytes, base.data! + row * base.bytesPerRow, Int(job.width) * 4) }
        movement.draw(part, for: job, in: try canvas(job.size, data: pixels, rowBytes: rowBytes))
    }

    let count = isStill ? 60 : Int(Movement.seconds * 30)
    for n in 0..<count {
        while !input.isReadyForMoreMediaData {
            guard writer.status == .writing else { throw writer.error ?? Problem(text: "Stopped writing") }
            try await Task.sleep(for: .milliseconds(2))
        }
        var made: CVPixelBuffer?
        guard let pool = frames.pixelBufferPool, CVPixelBufferPoolCreatePixelBuffer(nil, pool, &made) == kCVReturnSuccess, let buffer = made else { throw Problem(text: "No frame") }
        let part = Double(n) / Double(count)
        if let whole { whole.draw(part, for: job, into: buffer) } else { try drawSpecks(part, into: buffer) }
        guard frames.append(buffer, withPresentationTime: CMTime(value: CMTimeValue(n), timescale: 30)) else { throw writer.error ?? Problem(text: "Frame refused") }
    }
    input.markAsFinished()
    writer.endSession(atSourceTime: CMTime(value: CMTimeValue(count), timescale: 30))
    await writer.finishWriting()
    guard writer.status == .completed else { throw writer.error ?? Problem(text: "Not finished") }
}

func makeVideo(_ job: Job) async throws {
    let asset = AVURLAsset(url: URL(fileURLWithPath: job.file))
    guard let track = try await asset.loadTracks(withMediaType: .video).first else { throw Problem(text: "No picture in the video") }
    let (range, natural, turned, rate) = try await track.load(.timeRange, .naturalSize, .preferredTransform, .nominalFrameRate)
    let end = job.end > 0 ? min(job.end, range.end.seconds) : range.end.seconds
    let chosen = CMTimeRange(start: CMTime(seconds: max(job.start, range.start.seconds), preferredTimescale: 600), end: CMTime(seconds: end, preferredTimescale: 600))

    let film = AVMutableComposition()
    guard let picture = film.addMutableTrack(withMediaType: .video, preferredTrackID: kCMPersistentTrackID_Invalid) else { throw Problem(text: "No track") }
    try picture.insertTimeRange(chosen, of: track, at: .zero)
    picture.preferredTransform = turned

    guard let export = AVAssetExportSession(asset: film, presetName: job.isInTheMiddle ? AVAssetExportPresetPassthrough : AVAssetExportPresetHEVCHighestQuality) else { throw Problem(text: "Can't export") }
    export.outputURL = URL(fileURLWithPath: job.out)
    export.outputFileType = .mov
    if !job.isInTheMiddle {
        let upright = CGRect(origin: .zero, size: natural).applying(turned), place = job.frame(of: upright.size)
        let shrink = min(1, upright.width / place.width)
        let layer = AVMutableVideoCompositionLayerInstruction(assetTrack: picture)
        layer.setTransform(turned.concatenating(CGAffineTransform(translationX: -upright.minX, y: -upright.minY))
            .concatenating(CGAffineTransform(scaleX: place.width / upright.width, y: place.height / upright.height))
            .concatenating(CGAffineTransform(translationX: place.minX, y: place.minY))
            .concatenating(CGAffineTransform(scaleX: shrink, y: shrink)), at: .zero)
        let step = AVMutableVideoCompositionInstruction()
        step.timeRange = CMTimeRange(start: .zero, duration: film.duration)
        step.layerInstructions = [layer]
        let plan = AVMutableVideoComposition()
        plan.renderSize = CGSize(width: (job.width * shrink / 2).rounded() * 2, height: (job.height * shrink / 2).rounded() * 2)
        plan.frameDuration = CMTime(value: 1, timescale: CMTimeScale(rate > 0 ? min(rate, 60).rounded() : 30))
        plan.instructions = [step]
        export.videoComposition = plan
    }
    await export.export()
    guard export.status == .completed else { throw export.error ?? Problem(text: "Export stopped") }
}

func describe(_ out: String) async throws {
    let asset = AVURLAsset(url: URL(fileURLWithPath: out))
    guard let track = try await asset.loadTracks(withMediaType: .video).first else { throw Problem(text: "The new video is empty") }
    let (size, rate) = try await track.load(.naturalSize, .nominalFrameRate)
    let facts: [String: Any] = ["duration": try await asset.load(.duration).seconds, "fps": Double(rate), "resolution": [size.width, size.height]]
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: facts))
}

do {
    guard CommandLine.arguments.count == 2 else { throw Problem(text: "Expected one job") }
    let job = try JSONDecoder().decode(Job.self, from: Data(CommandLine.arguments[1].utf8))
    if job.out.hasSuffix(".jpg") { try makeStill(job) } else {
        if job.isVideo { try await makeVideo(job) } else { try await makeMovingPicture(job) }
        try await describe(job.out)
    }
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
