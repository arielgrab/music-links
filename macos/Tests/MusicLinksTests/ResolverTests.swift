import XCTest
@testable import MusicLinks

private struct Stub: StreamingProvider {
    let services: [Service]
    var known: [Service: URL] = [:]
    var lookup: @Sendable () throws -> Results = { [:] }

    func parse(_ input: LinkInput) -> ParsedLink? {
        known.isEmpty ? nil : .youtubeVideo(id: "original", fromMusic: false)
    }

    func source(_ link: ParsedLink) async throws -> Source {
        Source(info: MediaInfo(kind: .song, title: "Creep", artist: "Radiohead"), urls: known)
    }

    func search(_ info: MediaInfo) async throws -> Results { try lookup() }
    func searchURL(_ service: Service, query: String) -> URL { HTTP.url("https://example.org", ["q": query]) }
}

final class ResolverTests: XCTestCase {
    func testParsersAndRegistry() {
        XCTAssertEqual(Resolver().providers.flatMap(\.services), Service.allCases)
        XCTAssertEqual(LinkParser.parse("https://music.apple.com/br/album/x/12?i=34"), .appleMusic(kind: .song, id: "34"))
        XCTAssertEqual(LinkParser.parse("spotify:track:abc"), .spotify(kind: .song, id: "abc"))
        XCTAssertEqual(LinkParser.parse("https://open.spotify.com/intl-pt/album/xyz"), .spotify(kind: .album, id: "xyz"))
        XCTAssertEqual(LinkParser.parse("https://youtu.be/abc"), .youtubeVideo(id: "abc", fromMusic: false))
        XCTAssertEqual(LinkParser.parse("https://music.youtube.com/playlist?list=x"), .youtubePlaylist(id: "x", fromMusic: true))
        XCTAssertNil(LinkParser.parse("https://example.org"))
    }

    func testPartialSourceFailuresAndAlternatives() async throws {
        let original = URL(string: "https://example.org/original")!
        let items = ([0] + Array(0..<10)).map {
            LinkOption(url: URL(string: "https://example.org/\($0)")!, title: "Creep", artist: "Radiohead")
        }
        let resolver = Resolver(providers: [
            Stub(services: [.youtube, .youtubeMusic], known: [.youtube: original]) {
                [.youtube: items, .youtubeMusic: items]
            },
            Stub(services: [.spotify]) { throw URLError(.timedOut) },
            Stub(services: [.appleMusic])
        ])
        let result = try await resolver.resolve("https://example.org")
        XCTAssertEqual(result.links.map(\.isSearchFallback), [false, false, true, true])
        XCTAssertEqual(result.links[0].url, original)
        XCTAssertEqual(result.links[1].options.map(\.url), items.dropFirst().prefix(8).map(\.url))
        XCTAssertEqual(result.links[2].url.query, "q=Radiohead%20Creep")
    }

    func testSpotifyWithoutKeychain() async throws {
        let client = SpotifyClient(country: "BR", useKeychain: false)
        let results = try await client.search(MediaInfo(kind: .song, title: "Creep", artist: "Radiohead"))
        XCTAssertTrue(results.isEmpty)
    }

    func testCompleteSourceSkipsSearch() async throws {
        let url = URL(string: "https://example.org")!
        let provider = Stub(services: [.youtube, .youtubeMusic], known: [.youtube: url, .youtubeMusic: url]) {
            XCTFail("Busca duplicada")
            return [:]
        }
        let result = try await Resolver(providers: [provider]).resolve(url.absoluteString)
        XCTAssertEqual(result.links.count, 2)
    }
}
