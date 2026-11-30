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
        var knownURLs: [Service: URL] = [:]

        switch parsed {
        case let .appleMusic(kind, id):
            info = try await apple.metadata(kind: kind, id: id)
            knownURLs[.appleMusic] = AppleMusicClient.url(kind: kind, id: id, country: country)
        case let .spotify(kind, id):
            info = try await spotify.metadata(kind: kind, id: id)
            knownURLs[.spotify] = SpotifyClient.url(kind: kind, id: id)
        case let .youtubeVideo(id, fromMusic):
            info = try await youtube.videoMetadata(id: id)
            let links = YouTubeMusicClient.links(videoID: id)
            knownURLs[fromMusic ? .youtubeMusic : .youtube] = fromMusic ? links.youtubeMusic : links.youtube
        case let .youtubePlaylist(id, _):
            info = try await youtube.playlistMetadata(id: id)
            let links = YouTubeMusicClient.links(playlistID: id)
            knownURLs[.youtube] = links.youtube
            knownURLs[.youtubeMusic] = links.youtubeMusic
        }

        var options = knownURLs.mapValues { [LinkOption(url: $0, title: info.title, artist: info.artist)] }

        let found = await withTaskGroup(of: [Service: [LinkOption]].self) { group in
            if options[.appleMusic] == nil {
                group.addTask { [.appleMusic: Self.options((try? await apple.find(info)) ?? [])] }
            }
            let credentials = SpotifyCredentials.current()
            if options[.spotify] == nil, credentials.isComplete {
                group.addTask { [.spotify: Self.options((try? await spotify.find(info, credentials: credentials)) ?? [])] }
            }
            if options[.youtube] == nil || options[.youtubeMusic] == nil {
                group.addTask {
                    let candidates = (try? await youtube.find(info)) ?? []
                    let youtubeOptions = candidates.compactMap { candidate in
                        candidate.extraURL.map { LinkOption(url: $0, title: candidate.title, artist: candidate.artist) }
                    }
                    return [.youtube: youtubeOptions, .youtubeMusic: Self.options(candidates)]
                }
            }
            var merged: [Service: [LinkOption]] = [:]
            for await partial in group { merged.merge(partial) { first, _ in first } }
            return merged
        }
        options.merge(found.filter { !$0.value.isEmpty }) { original, _ in original }

        let links = Service.allCases.map { service in
            if let serviceOptions = options[service] {
                return ServiceLink(service: service, options: Self.unique(serviceOptions), isSearchFallback: false)
            }
            let search = LinkOption(url: service.searchURL(for: info.searchQuery, country: country), title: info.title, artist: info.artist)
            return ServiceLink(service: service, options: [search], isSearchFallback: true)
        }
        return Resolution(info: info, links: links)
    }

    private static func options(_ candidates: [Candidate]) -> [LinkOption] {
        candidates.map { LinkOption(url: $0.url, title: $0.title, artist: $0.artist) }
    }

    private static func unique(_ options: [LinkOption]) -> [LinkOption] {
        var seen = Set<URL>()
        return Array(options.filter { seen.insert($0.url).inserted }.prefix(maxAlternatives))
    }
}
