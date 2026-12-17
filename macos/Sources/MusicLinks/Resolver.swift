import Foundation

struct Resolver {
    let providers: [any StreamingProvider]

    init(country: String = StoreCountry.current) {
        self.init(providers: ProviderRegistry.make(country: country))
    }

    init(providers: [any StreamingProvider]) {
        self.providers = providers
    }

    func identify(_ text: String) -> (provider: any StreamingProvider, link: ParsedLink)? {
        guard let input = LinkInput(text) else { return nil }
        for provider in providers {
            if let link = provider.parse(input) { return (provider, link) }
        }
        return nil
    }

    func resolve(_ text: String) async throws -> Resolution {
        guard let (origin, link) = identify(text) else { throw ResolveError.unsupportedURL }
        let source = try await origin.source(link)
        let info = source.info
        func option(_ url: URL) -> LinkOption {
            LinkOption(url: url, title: info.title, artist: info.artist)
        }
        var options = source.urls.mapValues { [option($0)] }
        await withTaskGroup(of: Results.self) { group in
            for provider in providers where provider.services.contains(where: { source.urls[$0] == nil }) {
                group.addTask { (try? await provider.search(info)) ?? [:] }
            }
            for await found in group {
                options.merge(found.filter { !$0.value.isEmpty }) { original, _ in original }
            }
        }

        let links = providers.flatMap { provider in
            provider.services.map { service in
                if let found = options[service] {
                    var seen = Set<URL>()
                    let unique = Array(found.filter { seen.insert($0.url).inserted }.prefix(8))
                    return ServiceLink(service: service, options: unique, isSearchFallback: false)
                }
                let url = provider.searchURL(service, query: info.searchQuery)
                return ServiceLink(service: service, options: [option(url)], isSearchFallback: true)
            }
        }
        return Resolution(info: info, links: links)
    }
}
