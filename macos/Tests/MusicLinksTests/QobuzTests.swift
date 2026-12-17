import XCTest
@testable import MusicLinks

final class QobuzTests: XCTestCase {
    private let provider = QobuzProvider(country: "BR")
    private let tracks: [String: Any] = ["tracks": [
        ["id": 339336807, "title": "Here We Go", "artist": "Carl Money Moss"],
        ["id": 33933680, "title": "Creep", "artist": "Radiohead", "album": "Pablo Honey",
         "url": "https://www.qobuz.com/br-pt/album/pablo-honey-radiohead/0634904077969"]
    ]]

    func testLinks() {
        XCTAssertEqual(LinkParser.parse("https://open.qobuz.com/track/33933680?x=1"), .qobuz(kind: .song, id: "33933680"))
        XCTAssertEqual(LinkParser.parse("https://play.qobuz.com/album/a123"), .qobuz(kind: .album, id: "a123"))
        XCTAssertEqual(LinkParser.parse("https://www.qobuz.com/br-pt/album/example/001"), .qobuz(kind: .album, id: "001"))
        XCTAssertNil(LinkParser.parse("https://open.qobuz.com/track/abc"))
        XCTAssertNil(LinkParser.parse("https://open.qobuz.com/playlist/123"))
        XCTAssertNil(LinkParser.parse("https://open.qobuz.com.example.org/album/123"))
    }

    func testExactTrackUsesTrackIDInsteadOfAlbumURL() {
        let item = provider.exact(tracks, kind: .song, id: "33933680")
        XCTAssertEqual(item?.url.absoluteString, "https://open.qobuz.com/track/33933680")
        XCTAssertEqual(item?.title, "Creep")
        XCTAssertNil(provider.exact(tracks, kind: .song, id: "3393368"))
        XCTAssertNil(provider.exact(tracks, kind: .album, id: "33933680"))
    }

    func testAlbumsFromTracksArraysAndObjects() {
        let item = provider.exact(tracks, kind: .album, id: "0634904077969")
        XCTAssertEqual(item?.title, "Pablo Honey")
        XCTAssertEqual(item?.url.absoluteString, "https://open.qobuz.com/album/0634904077969")
        let row = ["id": "a12", "title": "Album", "artist": "Artist"]
        for albums: Any in [[row] as Any, ["a12": row] as Any] {
            XCTAssertEqual(provider.exact(["albums": albums], kind: .album, id: "a12")?.title, "Album")
        }
        XCTAssertTrue(provider.candidates(["tracks": [NSNull(), [:]]], kind: .song).isEmpty)
    }

    func testMarketAndSearchFallback() {
        XCTAssertEqual(provider.market, "br-pt")
        XCTAssertEqual(QobuzProvider(country: "GB").market, "gb-en")
        XCTAssertEqual(QobuzProvider(country: "XX").market, "us-en")
        let url = provider.searchURL(.qobuz, query: "A & B")
        XCTAssertEqual(URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems?.first?.value, "A & B")
    }
}
