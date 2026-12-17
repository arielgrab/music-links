import Foundation

enum ParsedLink: Equatable {
    case appleMusic(kind: MediaKind, id: String)
    case qobuz(kind: MediaKind, id: String)
    case spotify(kind: MediaKind, id: String)
    case youtubeVideo(id: String, fromMusic: Bool)
    case youtubePlaylist(id: String, fromMusic: Bool)
}

struct LinkInput {
    let host: String
    let path: [String]
    let query: [String: String]
    let url: URLComponents

    init?(_ text: String) {
        guard let components = URLComponents(string: text.trimmingCharacters(in: .whitespacesAndNewlines)) else { return nil }
        url = components
        host = components.host?.lowercased() ?? ""
        path = components.path.split(separator: "/").map(String.init)
        query = Dictionary(
            (components.queryItems ?? []).compactMap { item in item.value.map { (item.name, $0) } },
            uniquingKeysWith: { first, _ in first }
        )
    }
}

enum LinkParser {
    static func parse(_ text: String) -> ParsedLink? {
        Resolver().identify(text)?.link
    }
}
