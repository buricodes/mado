enum VariantSelection {
    static func variant(
        for policy: PlaybackPolicy,
        sourceIsHDR: Bool?,
        sourceFPS: Int,
        variants: [VideoVariant],
    ) -> VideoVariant? {
        tier(for: policy, sourceFPS: sourceFPS, tiers: variants.filter { $0.supports(sourceIsHDR: sourceIsHDR) }, fps: \.fps)
    }

    static func tier<T>(for policy: PlaybackPolicy, sourceFPS: Int, tiers: [T], fps: KeyPath<T, Int>) -> T? {
        let sorted = tiers.filter { $0[keyPath: fps] > 0 }.sorted { $0[keyPath: fps] > $1[keyPath: fps] }

        switch policy {
        case .paused:
            return nil
        case .full:
            guard let top = sorted.first, top[keyPath: fps] >= sourceFPS else { return nil }
            return top
        case .reduced:
            return sorted.first { $0[keyPath: fps] < sourceFPS } ?? sorted.last
        case .minimal:
            return sorted.last
        }
    }
}
