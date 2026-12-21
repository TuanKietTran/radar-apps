import RadarUI
import SwiftUI

// App entry point. In Xcode: create an iOS App target, add this file,
// and add the RadarShell Swift package (RadarUI product) as a dependency.
// See ../README.md.
@main
struct RadarApp: App {
    @StateObject private var store = RadarStore.makeDefault()

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(store)
        }
    }
}
