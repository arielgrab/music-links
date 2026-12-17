import XCTest
@testable import MusicLinks

final class LiveTests: XCTestCase {
    func testQobuzAlbumAndTrack() async throws {
        try XCTSkipUnless(ProcessInfo.processInfo.environment["MUSICLINKS_LIVE"] == "1", "Requer acesso ao Qobuz")
        let resolver = Resolver(providers: [QobuzProvider(country: "BR")])
        let result = try await resolver.resolve("https://open.qobuz.com/album/eeoc0adqjm94a")
        XCTAssertEqual(result.info.artist, "David Guetta")
        XCTAssertEqual(result.info.kind, .album)
        let track = try await resolver.resolve("https://play.qobuz.com/track/54392683")
        XCTAssertEqual(track.info.artist, "Elis Regina")
    }
}
