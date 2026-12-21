// swift-tools-version: 5.9
import PackageDescription

// Radar iOS shell. RadarBridge is Foundation-only so it builds and tests
// on Linux; RadarUI is SwiftUI and compiles only where SwiftUI exists.
// The generated Crux/uniffi bindings (crates/radar-ffi, owned by core)
// plug in behind RadarCoreBridge; see README.md.
let package = Package(
    name: "RadarShell",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "RadarBridge", targets: ["RadarBridge"]),
        .library(name: "RadarUI", targets: ["RadarUI"]),
    ],
    targets: [
        .target(name: "RadarBridge"),
        .target(name: "RadarUI", dependencies: ["RadarBridge"]),
        .testTarget(name: "RadarBridgeTests", dependencies: ["RadarBridge"]),
    ]
)
