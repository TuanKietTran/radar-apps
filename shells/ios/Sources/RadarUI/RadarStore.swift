#if canImport(SwiftUI)
import Foundation
import RadarBridge
import SwiftUI

/// SwiftUI-facing wrapper around the core bridge. Holds no state of its
/// own beyond the latest ViewModel the core published.
@MainActor
public final class RadarStore: ObservableObject {
    @Published public private(set) var viewModel: AppViewModel
    public let tokenStore: TokenStore
    private let bridge: RadarCoreBridge

    public init(bridge: RadarCoreBridge, tokenStore: TokenStore) {
        self.bridge = bridge
        self.tokenStore = tokenStore
        self.viewModel = bridge.viewModel
        bridge.onChange = { [weak self, weak bridge] in
            guard let self, let bridge else { return }
            Task { @MainActor in self.viewModel = bridge.viewModel }
        }
    }

    public func send(_ event: CoreEvent) { bridge.send(event) }

    /// Default wiring until radar-ffi lands: stub core + Keychain token.
    public static func makeDefault() -> RadarStore {
        let tokenStore = makeDefaultTokenStore()
        return RadarStore(bridge: StubCoreBridge(tokenStore: tokenStore), tokenStore: tokenStore)
    }
}
#endif
