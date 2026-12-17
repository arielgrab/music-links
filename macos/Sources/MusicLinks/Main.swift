import AppKit
import SwiftUI

struct MusicLinksApp: App {
    @NSApplicationDelegateAdaptor(MenuController.self) private var controller

    var body: some Scene {
        Settings { EmptyView() }
    }
}

@MainActor
final class MenuController: NSObject, NSApplicationDelegate {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private let model = ConverterModel()
    private lazy var popover = Self.makePopover(model: model)

    static func makePopover(model: ConverterModel) -> NSPopover {
        let host = NSHostingController(rootView: ContentView(model: model))
        host.sizingOptions = [.preferredContentSize]
        let popover = NSPopover()
        popover.behavior = .transient
        popover.animates = false
        popover.contentViewController = host
        return popover
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        guard let button = item.button else { return }
        button.image = Self.menuBarIcon ?? NSImage(systemSymbolName: "music.note.list", accessibilityDescription: "Music Links")
        button.toolTip = "Music Links"
        button.target = self
        button.action = #selector(toggle)
    }

    @objc private func toggle(_ button: NSStatusBarButton) {
        if popover.isShown {
            popover.performClose(nil)
            return
        }
        model.pasteAndConvert()
        popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
        popover.contentViewController?.view.window?.makeKey()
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
            let options = args.dropFirst(3)
            let country = options.first { $0 != "--no-keychain" }?.uppercased() ?? StoreCountry.current
            resolveFromCommandLine(args[2], country: country, useKeychain: !options.contains("--no-keychain"))
        } else {
            MusicLinksApp.main()
        }
    }

    private static func resolveFromCommandLine(_ link: String, country: String, useKeychain: Bool) {
        let done = DispatchSemaphore(value: 0)
        Task.detached {
            do {
                let providers = ProviderRegistry.make(country: country, useKeychain: useKeychain)
                let result = try await Resolver(providers: providers).resolve(link)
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
