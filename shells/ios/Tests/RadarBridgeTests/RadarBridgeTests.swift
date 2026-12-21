import XCTest
@testable import RadarBridge

final class RadarBridgeTests: XCTestCase {
    func testStubRefreshMarksLoadedAndNotifies() {
        let bridge = StubCoreBridge(tokenStore: InMemoryTokenStore())
        var notified = 0
        bridge.onChange = { notified += 1 }
        bridge.send(.appStarted)
        bridge.send(.refreshOpportunities)
        XCTAssertEqual(bridge.viewModel.overview.state, .loaded)
        XCTAssertEqual(bridge.viewModel.opportunitiesState, .loaded)
        XCTAssertTrue(bridge.viewModel.opportunities.isEmpty)
        XCTAssertEqual(notified, 2)
    }

    func testStubSettingsAndTokenPresence() throws {
        let tokens = InMemoryTokenStore()
        let bridge = StubCoreBridge(tokenStore: tokens)
        XCTAssertEqual(bridge.viewModel.settings.serverURL, "http://127.0.0.1:8000")
        XCTAssertFalse(bridge.viewModel.settings.hasToken)
        try tokens.saveToken("secret")
        bridge.send(.saveSettings(serverURL: "http://127.0.0.1:9000"))
        XCTAssertEqual(bridge.viewModel.settings.serverURL, "http://127.0.0.1:9000")
        XCTAssertTrue(bridge.viewModel.settings.hasToken)
        try tokens.deleteToken()
        bridge.send(.refreshOverview)
        XCTAssertFalse(bridge.viewModel.settings.hasToken)
    }

    func testAppStartedLoadsEveryTab() {
        let bridge = StubCoreBridge(tokenStore: InMemoryTokenStore())
        bridge.send(.appStarted)
        XCTAssertEqual(bridge.viewModel.overview.state, .loaded)
        XCTAssertEqual(bridge.viewModel.opportunitiesState, .loaded)
        XCTAssertEqual(bridge.viewModel.matchesState, .loaded)
        XCTAssertEqual(bridge.viewModel.proposalsState, .loaded)
        XCTAssertEqual(bridge.viewModel.submissionsState, .loaded)
    }

    func testSaveSettingsRejectsBlankAndInvalid() {
        let bridge = StubCoreBridge(tokenStore: InMemoryTokenStore())
        for bad in ["", "   ", "not a url", "ftp://example.com", "http://",
                    "https://user:pass@radar.example.com", "https://radar.example.com/?x=1",
                    "https://radar.example.com/#frag"] {
            bridge.send(.saveSettings(serverURL: bad))
            XCTAssertEqual(bridge.viewModel.settings.serverURL, "http://127.0.0.1:8000", bad)
        }
        bridge.send(.saveSettings(serverURL: " https://radar.example.com/ "))
        XCTAssertEqual(bridge.viewModel.settings.serverURL, "https://radar.example.com")
    }

    func testTokenChangedUpdatesPresenceWithoutRefresh() throws {
        let tokens = InMemoryTokenStore()
        let bridge = StubCoreBridge(tokenStore: tokens)
        try tokens.saveToken("secret")
        bridge.send(.tokenChanged)
        XCTAssertTrue(bridge.viewModel.settings.hasToken)
        XCTAssertEqual(bridge.viewModel.overview.state, .idle)
        try tokens.deleteToken()
        bridge.send(.tokenChanged)
        XCTAssertFalse(bridge.viewModel.settings.hasToken)
        XCTAssertEqual(bridge.viewModel.overview.state, .idle)
    }

    func testInMemoryTokenStoreRoundTrip() throws {
        let tokens = InMemoryTokenStore()
        XCTAssertNil(tokens.loadToken())
        try tokens.saveToken("abc")
        XCTAssertEqual(tokens.loadToken(), "abc")
        try tokens.deleteToken()
        XCTAssertNil(tokens.loadToken())
    }

    func testHttpExecutorRejectsInvalidURL() {
        let executor = HttpEffectExecutor(tokenStore: InMemoryTokenStore())
        let effect = HttpEffect(id: "1", method: "GET", url: "", headers: [:], body: nil)
        var result: CoreEvent?
        executor.execute(effect) { result = $0 }
        XCTAssertEqual(result, .httpFailed(id: "1", message: "invalid URL from core"))
    }
}
