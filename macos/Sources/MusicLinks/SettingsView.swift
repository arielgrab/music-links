import SwiftUI

struct SettingsView: View {
    let onBack: () -> Void

    @State private var clientID = SpotifyCredentials.current().clientID
    @State private var clientSecret = SpotifyCredentials.current().clientSecret
    @State private var saved = false
    @State private var country = UserDefaults.standard.string(forKey: StoreCountry.defaultsKey) ?? ""

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Button(action: onBack) {
                    Label("Voltar", systemImage: "chevron.left")
                }
                .buttonStyle(.borderless)
                Spacer()
                Text("Configurações").font(.headline)
                Spacer()
                Color.clear.frame(width: 60, height: 1)
            }

            Divider()

            Text("País da loja").font(.headline)
            Text("Código de duas letras da loja do Apple Music, Spotify e Qobuz (ex.: BR, US). Use o mesmo país da sua conta: o catálogo muda de um país para outro. Em branco, usa a região do Mac (\(Locale.current.region?.identifier ?? "BR")).")
                .font(.caption).foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
            TextField("BR", text: $country)
                .textFieldStyle(.roundedBorder)
                .frame(width: 60)
                .onChange(of: country) { value in
                    let code = String(value.uppercased().filter { $0.isASCII && $0.isLetter }.prefix(2))
                    if code != value { country = code }
                    if code.isEmpty {
                        UserDefaults.standard.removeObject(forKey: StoreCountry.defaultsKey)
                    } else if StoreCountry.isValid(code) {
                        UserDefaults.standard.set(code, forKey: StoreCountry.defaultsKey)
                    }
                }

            Divider()

            Text("Spotify").font(.headline)
            Text("Para achar o link direto no Spotify, crie um app em developer.spotify.com/dashboard com a Web API habilitada e cole o Client ID e o Client Secret. Sem isso, o Spotify aparece como link de busca.")
                .font(.caption).foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
            TextField("Client ID", text: $clientID)
                .textFieldStyle(.roundedBorder)
                .onChange(of: clientID) { _ in saved = false }
            SecureField("Client Secret", text: $clientSecret)
                .textFieldStyle(.roundedBorder)
                .onChange(of: clientSecret) { _ in saved = false }
            HStack {
                Button("Salvar") {
                    SpotifyCredentials.save(clientID: clientID, clientSecret: clientSecret)
                    saved = true
                }
                .keyboardShortcut(.defaultAction)
                if saved { Text("Salvo no Keychain").font(.caption).foregroundStyle(.secondary) }
            }
        }
    }
}
