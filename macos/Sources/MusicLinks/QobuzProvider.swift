import Foundation

struct QobuzProvider: StreamingProvider {
    let country: String
    let services: [Service] = [.qobuz]

    var market: String {
        let code = country.lowercased()
        let language: String
        switch code {
        case "br", "pt": language = "pt"
        case "ar", "cl", "co", "es", "mx": language = "es"
        case "at", "ch", "de": language = "de"
        case "be", "fr", "lu": language = "fr"
        case "it": language = "it"
        case "jp": language = "ja"
        case "au", "ca", "dk", "fi", "gb", "ie", "nl", "no", "nz", "se", "us": language = "en"
        default: return "us-en"
        }
        return "\(code)-\(language)"
    }

    private func valid(_ id: String, kind: MediaKind) -> Bool {
        !id.isEmpty && id.allSatisfy { $0.isASCII && ($0.isNumber || (kind == .album && $0.isLetter)) }
    }

    func parse(_ input: LinkInput) -> ParsedLink? {
        guard ["http", "https"].contains(input.url.scheme?.lowercased()) else { return nil }
        let path = input.path
        guard let id = path.last else { return nil }
        let kind: MediaKind
        switch input.host {
        case "open.qobuz.com", "play.qobuz.com":
            guard path.count == 2, ["track", "album"].contains(path[0]) else { return nil }
            kind = path[0] == "track" ? .song : .album
        case "www.qobuz.com", "qobuz.com":
            guard path.count == 4, path[1] == "album" else { return nil }
            kind = .album
        default: return nil
        }
        return valid(id, kind: kind) ? .qobuz(kind: kind, id: id) : nil
    }

    func searchURL(_ service: Service, query: String) -> URL {
        HTTP.url("https://www.qobuz.com/\(market)/search", ["q": query])
    }

    private func fetch(_ query: String, market: String) async throws -> [String: Any] {
        let url = HTTP.url("https://www.qobuz.com/v4/\(market)/catalog/search/autosuggest", ["q": query, "limit": "10"])
        var request = URLRequest(url: url)
        request.setValue("XMLHttpRequest", forHTTPHeaderField: "X-Requested-With")
        return try await HTTP.json(request)
    }

    func candidates(_ json: [String: Any], kind: MediaKind) -> [Candidate] {
        typealias Row = [String: Any]
        func rows(_ key: String) -> [Row] {
            if let dict = json[key] as? [String: Row] { return dict.keys.sorted().compactMap { dict[$0] } }
            return (json[key] as? [Any] ?? []).compactMap { $0 as? Row }
        }
        func candidate(_ row: Row, fromTrack: Bool = false) -> Candidate? {
            guard let artist = row["artist"] as? String, !artist.isEmpty,
                  let title = row[fromTrack ? "album" : "title"] as? String, !title.isEmpty else { return nil }
            let id: String
            if fromTrack {
                guard let raw = row["url"] as? String, let input = LinkInput(raw),
                      case let .qobuz(.album, albumID) = parse(input) else { return nil }
                id = albumID
            } else {
                id = row["id"] as? String ?? (row["id"] as? NSNumber)?.stringValue ?? ""
            }
            let segment = kind == .album ? "album" : "track"
            guard valid(id, kind: kind), let url = URL(string: "https://open.qobuz.com/\(segment)/\(id)") else { return nil }
            return Candidate(title: title, artist: artist, url: url, album: kind == .song ? row["album"] as? String : nil)
        }
        if kind == .song { return rows("tracks").compactMap { candidate($0) } }
        // Algumas lojas só informam o álbum nos resultados de faixas.
        return rows("albums").compactMap { candidate($0) } + rows("tracks").compactMap { candidate($0, fromTrack: true) }
    }

    func exact(_ json: [String: Any], kind: MediaKind, id: String) -> Candidate? {
        candidates(json, kind: kind).first { $0.url.lastPathComponent == id }
    }

    func source(_ link: ParsedLink) async throws -> Source {
        guard case let .qobuz(kind, id) = link else { throw ResolveError.unsupportedURL }
        let markets = kind == .album && market != "us-en" ? [market, "us-en"] : [market]
        for region in markets {
            guard let json = try? await fetch(id, market: region),
                  let item = exact(json, kind: kind, id: id) else { continue }
            let info = MediaInfo(kind: kind, title: item.title, artist: item.artist, album: item.album)
            return Source(info: info, urls: [.qobuz: item.url])
        }
        throw ResolveError.metadataUnavailable
    }

    func search(_ info: MediaInfo) async throws -> Results {
        let json = try await fetch(info.searchQuery, market: market)
        let ranked = Matcher.ranked(candidates(json, kind: info.kind), for: info)
        return [.qobuz: ranked.map(LinkOption.init)]
    }
}
