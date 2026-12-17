import Foundation

struct AppleMusicClient {
    let country: String

    func metadata(kind: MediaKind, id: String) async throws -> MediaInfo {
        let json = try await HTTP.json(HTTP.url("https://itunes.apple.com/lookup", ["id": id, "country": country]))
        guard let item = (json["results"] as? [[String: Any]])?.first,
              let artist = item["artistName"] as? String else { throw ResolveError.metadataUnavailable }
        let album = (item["collectionName"] as? String).map(Matcher.baseTitle)
        let year = Matcher.year(from: item["releaseDate"] as? String)
        switch kind {
        case .song:
            guard let title = item["trackName"] as? String else { throw ResolveError.metadataUnavailable }
            return MediaInfo(kind: .song, title: title, artist: artist, album: album, year: year)
        case .album:
            guard let album else { throw ResolveError.metadataUnavailable }
            return MediaInfo(kind: .album, title: album, artist: artist, year: year)
        }
    }

    func find(_ info: MediaInfo) async throws -> [Candidate] {
        let entity = info.kind == .song ? "song" : "album"
        let url = HTTP.url("https://itunes.apple.com/search", [
            "term": info.searchQuery, "entity": entity, "country": country, "limit": "15",
        ])
        let results = (try await HTTP.json(url))["results"] as? [[String: Any]] ?? []
        let titleKey = info.kind == .song ? "trackName" : "collectionName"
        let urlKey = info.kind == .song ? "trackViewUrl" : "collectionViewUrl"
        let candidates = results.compactMap { item -> Candidate? in
            guard let title = item[titleKey] as? String, let artist = item["artistName"] as? String,
                  let link = item[urlKey] as? String, let url = URL(string: link) else { return nil }
            let album = info.kind == .song ? item["collectionName"] as? String : nil
            let year = Matcher.year(from: item["releaseDate"] as? String)
            return Candidate(title: title, artist: artist, url: withoutTracking(url), album: album, year: year)
        }
        return Matcher.ranked(candidates, for: info)
    }

    static func url(kind: MediaKind, id: String, country: String) -> URL {
        let path = kind == .song ? "song/\(id)" : "album/\(id)"
        return URL(string: "https://music.apple.com/\(country.lowercased())/\(path)")!
    }

    private func withoutTracking(_ url: URL) -> URL {
        guard var components = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return url }
        components.queryItems = components.queryItems?.filter { $0.name != "uo" }
        if components.queryItems?.isEmpty == true { components.queryItems = nil }
        return components.url ?? url
    }
}

extension AppleMusicClient: StreamingProvider {
    var services: [Service] { [.appleMusic] }

    func parse(_ input: LinkInput) -> ParsedLink? {
        guard ["music.apple.com", "itunes.apple.com", "geo.music.apple.com"].contains(input.host) else { return nil }
        let (path, query) = (input.path, input.query)
        guard let typeIndex = path.firstIndex(where: { $0 == "album" || $0 == "song" }),
              let id = path.last, id.allSatisfy(\.isNumber) else { return nil }
        if path[typeIndex] == "song" { return .appleMusic(kind: .song, id: id) }
        if let trackID = query["i"] { return .appleMusic(kind: .song, id: trackID) }
        return .appleMusic(kind: .album, id: id)
    }

    func source(_ link: ParsedLink) async throws -> Source {
        guard case let .appleMusic(kind, id) = link else { throw ResolveError.unsupportedURL }
        return Source(info: try await metadata(kind: kind, id: id),
                      urls: [.appleMusic: Self.url(kind: kind, id: id, country: country)])
    }

    func search(_ info: MediaInfo) async throws -> Results {
        [.appleMusic: try await find(info).map(LinkOption.init)]
    }

    func searchURL(_ service: Service, query: String) -> URL {
        HTTP.url("https://music.apple.com/\(country.lowercased())/search", ["term": query])
    }
}
