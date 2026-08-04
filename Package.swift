// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "DontTouchVLv",
    platforms: [.macOS(.v13)],
    products: [
        .executable(name: "Dont-Touch-vlv", targets: ["DontTouchVLv"])
    ],
    targets: [
        .executableTarget(name: "DontTouchVLv")
    ]
)
