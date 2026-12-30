import AVFoundation
import ImageIO

func findVideoURL(forChoice videoID: String?) -> URL? {
    if let url = VideoLibrary.shared.playbackURL(for: videoID) {
        return url
    }

    let videoExtensions = ["mp4", "mov", "m4v"]
    for ext in videoExtensions {
        if let url = Bundle.main.url(forResource: "wallpaper", withExtension: ext) {
            return url
        }
    }

    return nil
}

func findVideoURL() -> URL? {
    findVideoURL(forChoice: PlaybackStore.currentVideoID)
}

func generateThumbnail(from videoURL: URL) async -> URL? {
    let asset = AVURLAsset(url: videoURL)
    let generator = AVAssetImageGenerator(asset: asset)
    generator.dynamicRangePolicy = .forceSDR
    generator.appliesPreferredTrackTransform = true
    generator.maximumSize = CGSize(width: 480, height: 270)

    let cgImage: CGImage
    do {
        cgImage = try await generator.image(at: .zero).image
    } catch {
        extensionLog("  Thumbnail generation failed: \(error)")
        return nil
    }

    let docsDir = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Documents")
    try? FileManager.default.createDirectory(at: docsDir, withIntermediateDirectories: true)
    let thumbnailURL = docsDir.appendingPathComponent("thumbnail.jpg")

    guard let dest = CGImageDestinationCreateWithURL(
        thumbnailURL as CFURL, "public.jpeg" as CFString, 1, nil,
    ) else {
        extensionLog("  Thumbnail: failed to create image destination")
        return nil
    }
    CGImageDestinationAddImage(dest, cgImage, [
        kCGImageDestinationLossyCompressionQuality: 0.85,
    ] as CFDictionary)
    guard CGImageDestinationFinalize(dest) else {
        extensionLog("  Thumbnail: failed to finalize")
        return nil
    }

    extensionLog("  Thumbnail saved: \(thumbnailURL.path)")
    return thumbnailURL
}
