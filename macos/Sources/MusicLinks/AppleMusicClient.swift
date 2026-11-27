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

    func find(_ info: MediaInfo) async throws -> [URL] {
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
        return Matcher.ranked(candidates, for: info).map(\.url)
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
