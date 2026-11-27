import AppKit
import SwiftUI

@MainActor
final class ConverterModel: ObservableObject {
    @Published var input = ""
    @Published var resolution: Resolution?
    @Published var error: String?
    @Published var isLoading = false
    @Published var copied: Service?

    private var task: Task<Void, Never>?
    private var copiedReset: Task<Void, Never>?

    func markCopied(_ service: Service) {
        copied = service
        copiedReset?.cancel()
        copiedReset = Task {
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            guard !Task.isCancelled else { return }
            copied = nil
        }
    }

    func pasteAndConvert() {
        guard let text = NSPasteboard.general.string(forType: .string),
              LinkParser.parse(text) != nil else { return }
        let link = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard link != input || (resolution == nil && !isLoading) else { return }
        input = link
        convert()
    }

    func convert() {
        task?.cancel()
        let text = input
        isLoading = true
        error = nil
        resolution = nil
        copiedReset?.cancel()
        copied = nil
        task = Task {
            do {
                let result = try await Resolver().resolve(text)
                guard !Task.isCancelled else { return }
                resolution = result
            } catch {
                guard !Task.isCancelled else { return }
                self.error = error.localizedDescription
            }
            isLoading = false
        }
    }

    func copy(_ text: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }

    func nextAlternative(for service: Service) {
        guard let i = resolution?.links.firstIndex(where: { $0.service == service }),
              let link = resolution?.links[i], link.hasAlternatives else { return }
        resolution?.links[i].index = (link.index + 1) % link.urls.count
        if copied == service { copied = nil }
    }

    func copyAll() {
        guard let resolution else { return }
        let lines = resolution.links.filter { !$0.isSearchFallback }.map { "\($0.service.displayName): \($0.url.absoluteString)" }
        copy(lines.joined(separator: "\n"))
    }
}

struct ContentView: View {
    @StateObject private var model = ConverterModel()
    @State private var showSettings = false

    var body: some View {
        Group {
            if showSettings {
                SettingsView { showSettings = false }
            } else {
                converter
            }
        }
        .padding(14)
        .frame(width: 440)
    }

    private var converter: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                TextField("Cole um link do Apple Music, Spotify ou YouTube", text: $model.input)
                    .textFieldStyle(.roundedBorder)
                    .onSubmit { model.convert() }
                Button("Colar") { model.pasteAndConvert() }
                    .help("Colar da área de transferência e converter")
            }

            if model.isLoading {
                HStack(spacing: 8) {
                    ProgressView().controlSize(.small)
                    Text("Procurando nos outros serviços…").foregroundStyle(.secondary)
                }
            }

            if let error = model.error {
                Text(error).foregroundStyle(.red).fixedSize(horizontal: false, vertical: true)
            }

            if let resolution = model.resolution {
                resultView(resolution)
            }

            Divider()

            HStack {
                Button {
                    showSettings = true
                } label: {
                    Image(systemName: "gearshape")
                }
                .buttonStyle(.borderless)
                .help("Configurações")
                Spacer()
                Button("Sair") { NSApp.terminate(nil) }
            }
        }
        .onAppear { model.pasteAndConvert() }
    }

    @ViewBuilder
    private func resultView(_ resolution: Resolution) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(resolution.info.title).font(.headline).lineLimit(2)
            Text("\(resolution.info.artist) · \(resolution.info.kind.displayName)")
                .foregroundStyle(.secondary).lineLimit(1)
        }

        VStack(spacing: 6) {
            ForEach(resolution.links) { link in
                HStack(spacing: 8) {
                    Text(link.service.displayName).frame(width: 105, alignment: .leading)
                    if link.isSearchFallback {
                        Text("não encontrado, abrir busca")
                            .foregroundStyle(.secondary).italic()
                            .frame(maxWidth: .infinity, alignment: .leading)
                    } else {
                        Text(link.url.absoluteString)
                            .font(.caption.monospaced()).foregroundStyle(.secondary)
                            .lineLimit(1).truncationMode(.middle)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        Button {
                            model.copy(link.url.absoluteString)
                            model.markCopied(link.service)
                        } label: {
                            Image(systemName: model.copied == link.service ? "checkmark" : "doc.on.doc")
                        }
                        .buttonStyle(.borderless)
                        .help("Copiar link")
                        Button {
                            model.nextAlternative(for: link.service)
                        } label: {
                            Image(systemName: "arrow.triangle.2.circlepath")
                        }
                        .buttonStyle(.borderless)
                        .disabled(!link.hasAlternatives)
                        .help(link.hasAlternatives
                              ? "Outra versão (\(link.index + 1) de \(link.urls.count))"
                              : "Sem outras versões encontradas")
                    }
                    Button {
                        NSWorkspace.shared.open(link.url)
                    } label: {
                        Image(systemName: link.isSearchFallback ? "magnifyingglass" : "arrow.up.right.square")
                    }
                    .buttonStyle(.borderless)
                    .help(link.isSearchFallback ? "Buscar no \(link.service.displayName)" : "Abrir")
                }
            }
        }

        Button("Copiar todos os links") { model.copyAll() }
    }
}
