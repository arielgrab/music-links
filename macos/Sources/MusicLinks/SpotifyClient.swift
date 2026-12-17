import Foundation

struct SpotifyCredentials {
    let clientID: String
    let clientSecret: String

    var isComplete: Bool { !clientID.isEmpty && !clientSecret.isEmpty }

    // Cada leitura do Keychain pode pedir autorização ao usuário: lê uma vez por execução e guarda em memória.
    private static let lock = NSLock()
    private static var cached: SpotifyCredentials?

    static func current() -> SpotifyCredentials {
        lock.lock()
        defer { lock.unlock() }
        if let cached { return cached }
        let loaded = SpotifyCredentials(
            clientID: Keychain.get("spotifyClientID") ?? "",
            clientSecret: Keychain.get("spotifyClientSecret") ?? ""
        )
        cached = loaded
        return loaded
    }

    static func save(clientID: String, clientSecret: String) {
        let credentials = SpotifyCredentials(
            clientID: clientID.trimmingCharacters(in: .whitespaces),
            clientSecret: clientSecret.trimmingCharacters(in: .whitespaces)
        )
        Keychain.set("spotifyClientID", credentials.clientID)
        Keychain.set("spotifyClientSecret", credentials.clientSecret)
        lock.lock()
        cached = credentials
        lock.unlock()
    }
}

struct SpotifyClient {
    let country: String
    var useKeychain = true

    func metadata(kind: MediaKind, id: String) async throws -> MediaInfo {
        let pageURL = Self.url(kind: kind, id: id)
        // Com UA de navegador o Spotify devolve a SPA sem as meta tags; UA de preview de link recebe o HTML completo.
        let html = try await HTTP.string(pageURL, userAgent: "facebookexternalhit/1.1")
        // og:description vem como "Artista · Álbum · Song · Ano" (música) ou "Artista · album · Ano · N songs".
        let description = HTMLMeta.content("og:description", in: html) ?? ""
        let parts = description.components(separatedBy: " · ")
        guard let artist = HTMLMeta.content("music:musician_description", in: html) ?? parts.first, !artist.isEmpty
        else { throw ResolveError.metadataUnavailable }
        let year = Matcher.year(from: HTMLMeta.content("music:release_date", in: html))

        switch kind {
        case .song:
            guard let title = HTMLMeta.content("og:title", in: html) else { throw ResolveError.metadataUnavailable }
            return MediaInfo(kind: .song, title: title, artist: artist, album: parts.count > 1 ? parts[1] : nil, year: year)
        case .album:
            let oembed = try await HTTP.json(HTTP.url("https://open.spotify.com/oembed", ["url": pageURL.absoluteString]))
            guard let title = oembed["title"] as? String else { throw ResolveError.metadataUnavailable }
            return MediaInfo(kind: .album, title: title, artist: artist, year: year)
        }
    }

    func find(_ info: MediaInfo, credentials: SpotifyCredentials) async throws -> [Candidate] {
        let token = try await accessToken(credentials)
        let type = info.kind == .song ? "track" : "album"
        var request = URLRequest(url: HTTP.url("https://api.spotify.com/v1/search", [
            "q": info.searchQuery, "type": type, "market": country, "limit": "10",
        ]))
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        let json = try await HTTP.json(request)
        let items = (json[type + "s"] as? [String: Any])?["items"] as? [[String: Any]] ?? []
        let candidates = items.compactMap { item -> Candidate? in
            guard let title = item["name"] as? String,
                  let artists = item["artists"] as? [[String: Any]],
                  let link = (item["external_urls"] as? [String: Any])?["spotify"] as? String,
                  let url = URL(string: link) else { return nil }
            let artist = artists.compactMap { $0["name"] as? String }.joined(separator: ", ")
            let albumObject = info.kind == .song ? item["album"] as? [String: Any] : item
            let album = info.kind == .song ? albumObject?["name"] as? String : nil
            let year = Matcher.year(from: albumObject?["release_date"] as? String)
            return Candidate(title: title, artist: artist, url: url, album: album, year: year)
        }
        return Matcher.ranked(candidates, for: info)
    }

    static func url(kind: MediaKind, id: String) -> URL {
        URL(string: "https://open.spotify.com/\(kind == .song ? "track" : "album")/\(id)")!
    }

    private func accessToken(_ credentials: SpotifyCredentials) async throws -> String {
        var request = URLRequest(url: URL(string: "https://accounts.spotify.com/api/token")!)
        request.httpMethod = "POST"
        let basic = Data("\(credentials.clientID):\(credentials.clientSecret)".utf8).base64EncodedString()
        request.setValue("Basic \(basic)", forHTTPHeaderField: "Authorization")
        request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        request.httpBody = Data("grant_type=client_credentials".utf8)
        guard let token = try await HTTP.json(request)["access_token"] as? String else {
            throw URLError(.userAuthenticationRequired)
        }
        return token
    }
}

extension SpotifyClient: StreamingProvider {
    var services: [Service] { [.spotify] }

    func parse(_ input: LinkInput) -> ParsedLink? {
        if input.url.scheme == "spotify", input.host.isEmpty {
            let parts = input.url.path.split(separator: ":").map(String.init)
            guard parts.count == 2, let kind = spotifyKind(parts[0]) else { return nil }
            return .spotify(kind: kind, id: parts[1])
        }
        let path = input.path
        guard ["open.spotify.com", "play.spotify.com"].contains(input.host),
              let index = path.firstIndex(where: { spotifyKind($0) != nil }), index + 1 < path.count,
              let kind = spotifyKind(path[index]) else { return nil }
        return .spotify(kind: kind, id: path[index + 1])
    }

    private func spotifyKind(_ segment: String) -> MediaKind? {
        switch segment {
        case "track": return .song
        case "album": return .album
        default: return nil
        }
    }

    func source(_ link: ParsedLink) async throws -> Source {
        guard case let .spotify(kind, id) = link else { throw ResolveError.unsupportedURL }
        return Source(info: try await metadata(kind: kind, id: id), urls: [.spotify: Self.url(kind: kind, id: id)])
    }

    func search(_ info: MediaInfo) async throws -> Results {
        guard useKeychain else { return [:] }
        let credentials = SpotifyCredentials.current()
        guard credentials.isComplete else { return [:] }
        return [.spotify: try await find(info, credentials: credentials).map(LinkOption.init)]
    }

    func searchURL(_ service: Service, query: String) -> URL {
        URL(string: "https://open.spotify.com/search/")!.appending(component: query)
    }
}
