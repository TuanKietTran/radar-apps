import Foundation
#if canImport(Security)
import Security
#endif

/// Bearer token for the Radar server. Stored only in the Keychain on
/// Apple platforms; never in UserDefaults, files, or logs.
public protocol TokenStore: AnyObject {
    func loadToken() -> String?
    func saveToken(_ token: String) throws
    func deleteToken() throws
}

public enum TokenStoreError: Error, Equatable {
    case keychain(status: Int32)
    case unavailableOnThisPlatform
}

/// In-memory store for tests and Linux builds. Not for shipping.
public final class InMemoryTokenStore: TokenStore {
    private var token: String?
    public init(token: String? = nil) { self.token = token }
    public func loadToken() -> String? { token }
    public func saveToken(_ token: String) throws { self.token = token }
    public func deleteToken() throws { token = nil }
}

#if canImport(Security)
/// Keychain-backed store (generic password, this-device-only).
public final class KeychainTokenStore: TokenStore {
    private let service: String
    private let account: String

    public init(service: String = "cloud.mashallow.radar", account: String = "radar-server-token") {
        self.service = service
        self.account = account
    }

    private var baseQuery: [String: Any] {
        [kSecClass as String: kSecClassGenericPassword,
         kSecAttrService as String: service,
         kSecAttrAccount as String: account]
    }

    public func loadToken() -> String? {
        var query = baseQuery
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var item: CFTypeRef?
        guard SecItemCopyMatching(query as CFDictionary, &item) == errSecSuccess,
              let data = item as? Data else { return nil }
        return String(data: data, encoding: .utf8)
    }

    public func saveToken(_ token: String) throws {
        let data = Data(token.utf8)
        let attributes: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
        ]
        let status = SecItemUpdate(baseQuery as CFDictionary, attributes as CFDictionary)
        if status == errSecItemNotFound {
            var add = baseQuery
            for (key, value) in attributes { add[key] = value }
            let addStatus = SecItemAdd(add as CFDictionary, nil)
            guard addStatus == errSecSuccess else { throw TokenStoreError.keychain(status: addStatus) }
        } else if status != errSecSuccess {
            throw TokenStoreError.keychain(status: status)
        }
    }

    public func deleteToken() throws {
        let status = SecItemDelete(baseQuery as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw TokenStoreError.keychain(status: status)
        }
    }
}
#endif

/// The store the app should use on this platform.
public func makeDefaultTokenStore() -> TokenStore {
    #if canImport(Security)
    return KeychainTokenStore()
    #else
    return InMemoryTokenStore()
    #endif
}
