import Foundation

struct Source {
    let info: MediaInfo
    let urls: [Service: URL]
}

typealias Results = [Service: [LinkOption]]

protocol StreamingProvider: Sendable {
    var services: [Service] { get }
    func parse(_ input: LinkInput) -> ParsedLink?
    func source(_ link: ParsedLink) async throws -> Source
    func search(_ info: MediaInfo) async throws -> Results
    func searchURL(_ service: Service, query: String) -> URL
}

enum ProviderRegistry {
    static func make(country: String, useKeychain: Bool = true) -> [any StreamingProvider] {
        [AppleMusicClient(country: country), SpotifyClient(country: country, useKeychain: useKeychain),
         YouTubeMusicClient(country: country), QobuzProvider(country: country)]
    }
}

extension LinkOption {
    init(_ candidate: Candidate) {
        self.init(url: candidate.url, title: candidate.title, artist: candidate.artist)
    }
}
