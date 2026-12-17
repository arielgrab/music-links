import Foundation

enum Service: String, CaseIterable, Identifiable {
    case appleMusic, spotify, youtube, youtubeMusic, qobuz

    var id: String { rawValue }

    var displayName: String {
        switch self {
        case .appleMusic: return "Apple Music"
        case .spotify: return "Spotify"
        case .youtube: return "YouTube"
        case .youtubeMusic: return "YouTube Music"
        case .qobuz: return "Qobuz"
        }
    }
}

enum MediaKind {
    case song, album

    var displayName: String { self == .song ? "Música" : "Álbum" }
}

struct MediaInfo {
    var kind: MediaKind
    var title: String
    var artist: String
    var album: String?
    var year: String? = nil

    var searchQuery: String { "\(Matcher.primaryArtist(artist)) \(Matcher.baseTitle(title))" }
}

struct LinkOption {
    let url: URL
    let title: String
    let artist: String

    var label: String { "\(title) - \(artist)" }
}

struct ServiceLink: Identifiable {
    let service: Service
    /// Resultados ordenados do mais provável para o menos; o botão de outra versão avança `index`.
    let options: [LinkOption]
    var index = 0
    let isSearchFallback: Bool

    var option: LinkOption { options[index] }
    var url: URL { option.url }
    var hasAlternatives: Bool { options.count > 1 }
    var id: Service { service }
}

struct Resolution {
    let info: MediaInfo
    var links: [ServiceLink]
}

enum StoreCountry {
    static let defaultsKey = "storeCountry"

    /// Loja usada nas buscas: a escolhida nas configurações ou, sem escolha, a região do Mac.
    static var current: String {
        if let stored = UserDefaults.standard.string(forKey: defaultsKey), isValid(stored) { return stored.uppercased() }
        return Locale.current.region?.identifier ?? "BR"
    }

    static func isValid(_ code: String) -> Bool {
        code.count == 2 && code.allSatisfy { $0.isASCII && $0.isLetter }
    }
}

enum ResolveError: LocalizedError {
    case unsupportedURL
    case metadataUnavailable

    var errorDescription: String? {
        switch self {
        case .unsupportedURL:
            return "Link não reconhecido. Use um link do Apple Music, Spotify, YouTube, YouTube Music ou Qobuz."
        case .metadataUnavailable:
            return "Não consegui ler as informações desse link."
        }
    }
}
