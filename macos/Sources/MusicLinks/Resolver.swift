import Foundation

struct Resolver {
    var country: String = StoreCountry.current

    private static let maxAlternatives = 8

    func resolve(_ text: String) async throws -> Resolution {
        guard let parsed = LinkParser.parse(text) else { throw ResolveError.unsupportedURL }

        let apple = AppleMusicClient(country: country)
        let spotify = SpotifyClient(country: country)
        let youtube = YouTubeMusicClient(country: country)

        let info: MediaInfo
        var known: [Service: [URL]] = [:]

        switch parsed {
        case let .appleMusic(kind, id):
            info = try await apple.metadata(kind: kind, id: id)
            known[.appleMusic] = [AppleMusicClient.url(kind: kind, id: id, country: country)]
        case let .spotify(kind, id):
            info = try await spotify.metadata(kind: kind, id: id)
            known[.spotify] = [SpotifyClient.url(kind: kind, id: id)]
        case let .youtubeVideo(id, fromMusic):
            info = try await youtube.videoMetadata(id: id)
            let links = YouTubeMusicClient.links(videoID: id)
            known[fromMusic ? .youtubeMusic : .youtube] = [fromMusic ? links.youtubeMusic : links.youtube]
        case let .youtubePlaylist(id, _):
            info = try await youtube.playlistMetadata(id: id)
            let links = YouTubeMusicClient.links(playlistID: id)
            known[.youtube] = [links.youtube]
            known[.youtubeMusic] = [links.youtubeMusic]
        }

        let found = await withTaskGroup(of: [Service: [URL]].self) { group in
            if known[.appleMusic] == nil {
                group.addTask { [.appleMusic: (try? await apple.find(info)) ?? []] }
            }
            let credentials = SpotifyCredentials.current()
            if known[.spotify] == nil, credentials.isComplete {
                group.addTask { [.spotify: (try? await spotify.find(info, credentials: credentials)) ?? []] }
            }
            if known[.youtube] == nil || known[.youtubeMusic] == nil {
                group.addTask {
                    let links = (try? await youtube.find(info)) ?? []
                    return [.youtube: links.map(\.youtube), .youtubeMusic: links.map(\.youtubeMusic)]
                }
            }
            var merged: [Service: [URL]] = [:]
            for await partial in group { merged.merge(partial) { first, _ in first } }
            return merged
        }
        known.merge(found.filter { !$0.value.isEmpty }) { original, _ in original }

        let links = Service.allCases.map { service in
            if let urls = known[service] {
                return ServiceLink(service: service, urls: Self.unique(urls), isSearchFallback: false)
            }
            let search = service.searchURL(for: info.searchQuery, country: country)
            return ServiceLink(service: service, urls: [search], isSearchFallback: true)
        }
        return Resolution(info: info, links: links)
    }

    private static func unique(_ urls: [URL]) -> [URL] {
        var seen = Set<URL>()
        return Array(urls.filter { seen.insert($0).inserted }.prefix(maxAlternatives))
    }
}
