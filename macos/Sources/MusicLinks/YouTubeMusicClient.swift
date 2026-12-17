import Foundation

struct YouTubeLinks {
    let youtube: URL
    let youtubeMusic: URL
}

struct YouTubeMusicClient {
    let country: String

    // Parâmetros de filtro da busca do YouTube Music ("Músicas" e "Álbuns").
    private static let songsFilter = "EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D"
    private static let albumsFilter = "EgWKAQIYAWoKEAkQAxAEEAUQCg%3D%3D"

    static func links(videoID: String) -> YouTubeLinks {
        YouTubeLinks(
            youtube: URL(string: "https://www.youtube.com/watch?v=\(videoID)")!,
            youtubeMusic: URL(string: "https://music.youtube.com/watch?v=\(videoID)")!
        )
    }

    static func links(playlistID: String) -> YouTubeLinks {
        YouTubeLinks(
            youtube: URL(string: "https://www.youtube.com/playlist?list=\(playlistID)")!,
            youtubeMusic: URL(string: "https://music.youtube.com/playlist?list=\(playlistID)")!
        )
    }

    func videoMetadata(id: String) async throws -> MediaInfo {
        let oembed = try await HTTP.json(HTTP.url("https://www.youtube.com/oembed", [
            "url": "https://www.youtube.com/watch?v=\(id)", "format": "json",
        ]))
        guard let rawTitle = oembed["title"] as? String, let rawAuthor = oembed["author_name"] as? String else {
            throw ResolveError.metadataUnavailable
        }
        let author = Matcher.cleanChannelName(rawAuthor)
        let title = Matcher.cleanVideoTitle(rawTitle, author: author)
        let guess = MediaInfo(kind: .song, title: title, artist: author)
        if let canonical = try? await searchSongs(guess.searchQuery).first(where: { Matcher.best([$0.candidate], for: guess) != nil }) {
            return canonical.info
        }
        return guess
    }

    func playlistMetadata(id: String) async throws -> MediaInfo {
        let json = try await post("browse", ["browseId": "VL" + id])
        for item in JSONWalk.objects(withKey: "musicResponsiveListItemRenderer", in: json) {
            let columns = Self.columns(item)
            if columns.count >= 3, !columns[1].isEmpty, !columns[2].isEmpty {
                return MediaInfo(kind: .album, title: columns[2], artist: columns[1])
            }
        }
        throw ResolveError.metadataUnavailable
    }

    /// Candidatos ordenados: `url` é o link do YouTube Music e `extraURL` o do YouTube.
    func find(_ info: MediaInfo) async throws -> [Candidate] {
        let candidates: [Candidate]
        switch info.kind {
        case .song: candidates = try await searchSongs(info.searchQuery).map(\.candidate)
        case .album: candidates = try await searchAlbums(info.searchQuery)
        }
        return Matcher.ranked(candidates, for: info).filter { $0.extraURL != nil }
    }

    private struct SongResult {
        let info: MediaInfo
        let candidate: Candidate
    }

    private func searchSongs(_ query: String) async throws -> [SongResult] {
        let json = try await post("search", ["query": query, "params": Self.songsFilter.removingPercentEncoding!])
        return JSONWalk.objects(withKey: "musicResponsiveListItemRenderer", in: json).compactMap { item in
            guard let videoID = (item["playlistItemData"] as? [String: Any])?["videoId"] as? String else { return nil }
            let title = Self.columns(item).first ?? ""
            let runs = Self.runs(item, column: 1)
            let artist = Self.runTexts(runs, pageType: "MUSIC_PAGE_TYPE_ARTIST").joined(separator: ", ")
            let album = Self.runTexts(runs, pageType: "MUSIC_PAGE_TYPE_ALBUM").first
            guard !title.isEmpty, !artist.isEmpty else { return nil }
            let links = Self.links(videoID: videoID)
            return SongResult(
                info: MediaInfo(kind: .song, title: title, artist: artist, album: album),
                candidate: Candidate(title: title, artist: artist, url: links.youtubeMusic, extraURL: links.youtube, album: album)
            )
        }
    }

    private func searchAlbums(_ query: String) async throws -> [Candidate] {
        let json = try await post("search", ["query": query, "params": Self.albumsFilter.removingPercentEncoding!])
        return JSONWalk.objects(withKey: "musicResponsiveListItemRenderer", in: json).compactMap { item in
            guard let playlistID = JSONWalk.objects(withKey: "watchPlaylistEndpoint", in: item)
                .first?["playlistId"] as? String else { return nil }
            let title = Self.columns(item).first ?? ""
            let runs = Self.runs(item, column: 1)
            let artist = Self.runTexts(runs, pageType: "MUSIC_PAGE_TYPE_ARTIST").joined(separator: ", ")
            guard !title.isEmpty, !artist.isEmpty else { return nil }
            // A segunda coluna termina no ano: "Album • Artista • 1987".
            let year = runs.compactMap { $0["text"] as? String }.last.flatMap(Matcher.year(from:))
            let links = Self.links(playlistID: playlistID)
            return Candidate(title: title, artist: artist, url: links.youtubeMusic, extraURL: links.youtube, year: year)
        }
    }

    private func post(_ endpoint: String, _ body: [String: Any]) async throws -> [String: Any] {
        var request = URLRequest(url: URL(string: "https://music.youtube.com/youtubei/v1/\(endpoint)?prettyPrint=false")!)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("https://music.youtube.com", forHTTPHeaderField: "Origin")
        var payload = body
        payload["context"] = ["client": [
            "clientName": "WEB_REMIX", "clientVersion": "1.20251101.01.00", "hl": "en", "gl": country,
        ]]
        request.httpBody = try JSONSerialization.data(withJSONObject: payload)
        return try await HTTP.json(request)
    }

    private static func runs(_ item: [String: Any], column: Int) -> [[String: Any]] {
        let columns = item["flexColumns"] as? [[String: Any]] ?? []
        guard column < columns.count,
              let renderer = columns[column]["musicResponsiveListItemFlexColumnRenderer"] as? [String: Any],
              let text = renderer["text"] as? [String: Any] else { return [] }
        return text["runs"] as? [[String: Any]] ?? []
    }

    private static func columns(_ item: [String: Any]) -> [String] {
        let count = (item["flexColumns"] as? [Any])?.count ?? 0
        return (0..<count).map { runs(item, column: $0).compactMap { $0["text"] as? String }.joined() }
    }

    private static func runTexts(_ runs: [[String: Any]], pageType: String) -> [String] {
        runs.filter { run in
            JSONWalk.objects(withKey: "browseEndpointContextMusicConfig", in: run)
                .contains { $0["pageType"] as? String == pageType }
        }.compactMap { $0["text"] as? String }
    }
}

extension YouTubeMusicClient: StreamingProvider {
    var services: [Service] { [.youtube, .youtubeMusic] }

    func parse(_ input: LinkInput) -> ParsedLink? {
        let (host, path, query) = (input.host, input.path, input.query)
        switch host {
        case "youtu.be":
            return path.first.map { .youtubeVideo(id: $0, fromMusic: false) }
        case "youtube.com", "www.youtube.com", "m.youtube.com", "music.youtube.com":
            let fromMusic = host == "music.youtube.com"
            if let v = query["v"] { return .youtubeVideo(id: v, fromMusic: fromMusic) }
            if path.first == "shorts", path.count > 1 { return .youtubeVideo(id: path[1], fromMusic: false) }
            if path.first == "playlist", let list = query["list"] { return .youtubePlaylist(id: list, fromMusic: fromMusic) }
            return nil
        default:
            return nil
        }
    }

    func source(_ link: ParsedLink) async throws -> Source {
        switch link {
        case let .youtubeVideo(id, fromMusic):
            let links = Self.links(videoID: id)
            let urls: [Service: URL] = fromMusic ? [.youtubeMusic: links.youtubeMusic] : [.youtube: links.youtube]
            return Source(info: try await videoMetadata(id: id), urls: urls)
        case let .youtubePlaylist(id, _):
            let links = Self.links(playlistID: id)
            return Source(info: try await playlistMetadata(id: id),
                          urls: [.youtube: links.youtube, .youtubeMusic: links.youtubeMusic])
        default: throw ResolveError.unsupportedURL
        }
    }

    func search(_ info: MediaInfo) async throws -> Results {
        let candidates = try await find(info)
        let videos = candidates.compactMap { item in
            item.extraURL.map { LinkOption(url: $0, title: item.title, artist: item.artist) }
        }
        return [.youtube: videos, .youtubeMusic: candidates.map(LinkOption.init)]
    }

    func searchURL(_ service: Service, query: String) -> URL {
        service == .youtube ? HTTP.url("https://www.youtube.com/results", ["search_query": query])
                            : HTTP.url("https://music.youtube.com/search", ["q": query])
    }
}
