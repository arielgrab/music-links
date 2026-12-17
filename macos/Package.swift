// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "MusicLinks",
    platforms: [.macOS(.v13)],
    targets: [
        .executableTarget(name: "MusicLinks", path: "Sources/MusicLinks"),
        .testTarget(name: "MusicLinksTests", dependencies: ["MusicLinks"])
    ]
)
