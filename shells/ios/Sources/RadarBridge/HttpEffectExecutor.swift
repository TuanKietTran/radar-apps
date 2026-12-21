import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

/// Executes HttpEffects the core emits, verbatim, and reports the raw
/// result back as a CoreEvent. Injects the bearer token from the
/// TokenStore when the core did not set an Authorization header.
/// The shell talks only to the Radar server URL the core provides;
/// it never contacts job boards and never enables real submissions.
public final class HttpEffectExecutor {
    private let session: URLSession
    private let tokenStore: TokenStore

    public init(tokenStore: TokenStore, session: URLSession = .shared) {
        self.tokenStore = tokenStore
        self.session = session
    }

    public func execute(_ effect: HttpEffect, completion: @escaping (CoreEvent) -> Void) {
        guard let url = URL(string: effect.url) else {
            completion(.httpFailed(id: effect.id, message: "invalid URL from core"))
            return
        }
        var request = URLRequest(url: url)
        request.httpMethod = effect.method
        for (field, value) in effect.headers {
            request.setValue(value, forHTTPHeaderField: field)
        }
        if request.value(forHTTPHeaderField: "Authorization") == nil,
           let token = tokenStore.loadToken(), !token.isEmpty {
            request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }
        request.httpBody = effect.body
        let task = session.dataTask(with: request) { data, response, error in
            if let error {
                completion(.httpFailed(id: effect.id, message: error.localizedDescription))
                return
            }
            let status = (response as? HTTPURLResponse)?.statusCode ?? 0
            completion(.httpResponse(id: effect.id, status: status, body: data ?? Data()))
        }
        task.resume()
    }
}
