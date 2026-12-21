#if canImport(SwiftUI)
import RadarBridge
import SwiftUI

struct SettingsView: View {
    @EnvironmentObject private var store: RadarStore
    @Environment(\.dismiss) private var dismiss
    @State private var serverURL = ""
    @State private var token = ""
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            Form {
                Section("Radar server") {
                    TextField("Server URL", text: $serverURL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                    Button("Save server") { store.send(.saveSettings(serverURL: serverURL)) }
                }
                Section("Access token") {
                    Text(store.viewModel.settings.hasToken ? "Token saved in Keychain" : "No token saved")
                        .foregroundStyle(.secondary)
                    SecureField("Bearer token", text: $token)
                    Button("Save token") {
                        do {
                            try store.tokenStore.saveToken(token)
                            token = ""
                            store.send(.refreshOverview) // re-read hasToken via core
                        } catch {
                            errorMessage = "Could not save token to Keychain."
                        }
                    }
                    .disabled(token.isEmpty)
                    if store.viewModel.settings.hasToken {
                        Button("Delete token", role: .destructive) {
                            do {
                                try store.tokenStore.deleteToken()
                                store.send(.refreshOverview)
                            } catch {
                                errorMessage = "Could not delete token from Keychain."
                            }
                        }
                    }
                }
                if let errorMessage {
                    Section { Text(errorMessage).foregroundStyle(.red) }
                }
            }
            .navigationTitle("Settings")
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
            .onAppear { serverURL = store.viewModel.settings.serverURL }
        }
    }
}
#endif
