import Foundation

enum ParsedLink: Equatable {
    case appleMusic(kind: MediaKind, id: String)
    case spotify(kind: MediaKind, id: String)
    case youtubeVideo(id: String, fromMusic: Bool)
    case youtubePlaylist(id: String, fromMusic: Bool)
}

enum LinkParser {
    static func parse(_ text: String) -> ParsedLink? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)

        if trimmed.hasPrefix("spotify:") {
            let parts = trimmed.split(separator: ":").map(String.init)
            guard parts.count == 3, let kind = spotifyKind(parts[1]) else { return nil }
            return .spotify(kind: kind, id: parts[2])
        }

        guard let components = URLComponents(string: trimmed),
              let host = components.host?.lowercased() else { return nil }
        let path = components.path.split(separator: "/").map(String.init)
        let query = Dictionary(
            (components.queryItems ?? []).compactMap { item in item.value.map { (item.name, $0) } },
            uniquingKeysWith: { first, _ in first }
        )

        switch host {
        case "music.apple.com", "itunes.apple.com", "geo.music.apple.com":
            return parseApple(path: path, query: query)
        case "open.spotify.com", "play.spotify.com":
            guard let index = path.firstIndex(where: { spotifyKind($0) != nil }), index + 1 < path.count,
                  let kind = spotifyKind(path[index]) else { return nil }
            return .spotify(kind: kind, id: path[index + 1])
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

    private static func spotifyKind(_ segment: String) -> MediaKind? {
        switch segment {
        case "track": return .song
        case "album": return .album
        default: return nil
        }
    }

    private static func parseApple(path: [String], query: [String: String]) -> ParsedLink? {
        guard let typeIndex = path.firstIndex(where: { $0 == "album" || $0 == "song" }),
              let id = path.last, id.allSatisfy(\.isNumber) else { return nil }
        if path[typeIndex] == "song" { return .appleMusic(kind: .song, id: id) }
        if let trackID = query["i"] { return .appleMusic(kind: .song, id: trackID) }
        return .appleMusic(kind: .album, id: id)
    }
}
