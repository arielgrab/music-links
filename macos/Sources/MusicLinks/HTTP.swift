import Foundation

enum HTTP {
    private static let session = URLSession(configuration: .ephemeral)
    private static let userAgent = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15"

    static func data(_ request: URLRequest) async throws -> Data {
        var request = request
        if request.value(forHTTPHeaderField: "User-Agent") == nil {
            request.setValue(userAgent, forHTTPHeaderField: "User-Agent")
        }
        request.timeoutInterval = 15
        let (data, response) = try await session.data(for: request)
        guard let http = response as? HTTPURLResponse, (200..<300).contains(http.statusCode) else {
            throw URLError(.badServerResponse)
        }
        return data
    }

    static func string(_ url: URL, userAgent: String? = nil) async throws -> String {
        var request = URLRequest(url: url)
        request.setValue(userAgent, forHTTPHeaderField: "User-Agent")
        return String(decoding: try await data(request), as: UTF8.self)
    }

    static func json(_ request: URLRequest) async throws -> [String: Any] {
        let object = try JSONSerialization.jsonObject(with: try await data(request))
        guard let dict = object as? [String: Any] else { throw URLError(.cannotParseResponse) }
        return dict
    }

    static func json(_ url: URL) async throws -> [String: Any] {
        try await json(URLRequest(url: url))
    }

    static func url(_ base: String, _ params: [String: String]) -> URL {
        var components = URLComponents(string: base)!
        components.queryItems = params.sorted { $0.key < $1.key }.map { URLQueryItem(name: $0.key, value: $0.value) }
        return components.url!
    }
}

enum JSONWalk {
    static func objects(withKey key: String, in value: Any) -> [[String: Any]] {
        var found: [[String: Any]] = []
        collect(key, value, &found)
        return found
    }

    private static func collect(_ key: String, _ value: Any, _ found: inout [[String: Any]]) {
        if let dict = value as? [String: Any] {
            if let match = dict[key] as? [String: Any] { found.append(match) }
            for child in dict.values { collect(key, child, &found) }
        } else if let array = value as? [Any] {
            for child in array { collect(key, child, &found) }
        }
    }
}

enum HTMLMeta {
    static func content(_ name: String, in html: String) -> String? {
        let escaped = NSRegularExpression.escapedPattern(for: name)
        let pattern = "<meta (?:property|name)=\"\(escaped)\" content=\"([^\"]*)\""
        guard let regex = try? NSRegularExpression(pattern: pattern),
              let match = regex.firstMatch(in: html, range: NSRange(html.startIndex..., in: html)),
              let range = Range(match.range(at: 1), in: html) else { return nil }
        return decodeEntities(String(html[range]))
    }

    static func decodeEntities(_ text: String) -> String {
        guard text.contains("&") else { return text }
        var result = text
        for (entity, char) in ["&amp;": "&", "&quot;": "\"", "&#x27;": "'", "&#39;": "'", "&lt;": "<", "&gt;": ">"] {
            result = result.replacingOccurrences(of: entity, with: char)
        }
        return result
    }
}
