import AppKit
import SwiftUI

struct MusicLinksApp: App {
    var body: some Scene {
        MenuBarExtra {
            ContentView()
        } label: {
            if let icon = Self.menuBarIcon {
                Image(nsImage: icon)
            } else {
                Image(systemName: "music.note.list")
            }
        }
        .menuBarExtraStyle(.window)
    }

    // Fora do .app (swift run) não há bundle de recursos, então cai no símbolo do sistema.
    private static let menuBarIcon: NSImage? = {
        guard let image = Bundle.main.image(forResource: "MenuBarIcon") else { return nil }
        image.isTemplate = true
        return image
    }()
}

@main
enum Entry {
    static func main() {
        let args = CommandLine.arguments
        if args.count >= 3, args[1] == "--resolve" {
            resolveFromCommandLine(args[2], country: args.count >= 4 ? args[3].uppercased() : StoreCountry.current)
        } else {
            MusicLinksApp.main()
        }
    }

    private static func resolveFromCommandLine(_ link: String, country: String) {
        let done = DispatchSemaphore(value: 0)
        Task.detached {
            do {
                let result = try await Resolver(country: country).resolve(link)
                let year = result.info.year.map { " (\($0))" } ?? ""
                print("\(result.info.kind.displayName): \(result.info.title) — \(result.info.artist)\(year)")
                for item in result.links {
                    if item.isSearchFallback {
                        print("\(item.service.displayName) (busca): \(item.url.absoluteString)")
                        continue
                    }
                    print("\(item.service.displayName): \(item.option.label) — \(item.url.absoluteString)")
                    for alternative in item.options.dropFirst() {
                        print("    alternativa: \(alternative.label) — \(alternative.url.absoluteString)")
                    }
                }
            } catch {
                print("Erro: \(error.localizedDescription)")
            }
            done.signal()
        }
        done.wait()
    }
}
