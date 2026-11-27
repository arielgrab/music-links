import Foundation

struct Candidate {
    let title: String
    let artist: String
    let url: URL
    var extraURL: URL? = nil
    var album: String? = nil
    var year: String? = nil
}

enum Matcher {
    static func best(_ candidates: [Candidate], for info: MediaInfo) -> Candidate? {
        ranked(candidates, for: info).first
    }

    // Exige que o artista bata: sem isso a busca traz covers e karaokês com o mesmo título.
    // Mesmo álbum e mesmo ano desempatam a favor da versão original (estúdio x ao vivo, remaster etc.).
    static func ranked(_ candidates: [Candidate], for info: MediaInfo) -> [Candidate] {
        let artist = normalize(primaryArtist(info.artist))
        let title = normalize(baseTitle(info.title))
        let variants = variantWords(info.title)

        let scored = candidates.compactMap { candidate -> (Candidate, Int)? in
            let candidateArtist = normalize(candidate.artist)
            guard !artist.isEmpty, !candidateArtist.isEmpty,
                  candidateArtist.contains(artist) || artist.contains(candidateArtist) else { return nil }
            let candidateTitle = normalize(baseTitle(candidate.title))
            var score: Int
            if candidateTitle == title {
                score = 3
            } else if candidateTitle.contains(title) || title.contains(candidateTitle) {
                score = 2
            } else {
                return nil
            }
            if normalize(candidate.title) == normalize(info.title) { score += 1 }
            if let album = info.album, let candidateAlbum = candidate.album,
               normalize(baseTitle(album)) == normalize(baseTitle(candidateAlbum)) { score += 1 }
            if let year = info.year, year == candidate.year { score += 1 }
            let candidateVariants = variantWords(candidate.title).union(variantWords(candidate.album ?? ""))
            score -= 2 * candidateVariants.subtracting(variants).count
            return (candidate, score)
        }
        return scored.enumerated()
            .sorted { ($0.element.1, -$0.offset) > ($1.element.1, -$1.offset) }
            .map(\.element.0)
    }

    static func year(from date: String?) -> String? {
        guard let date, date.count >= 4 else { return nil }
        let year = String(date.prefix(4))
        return year.allSatisfy(\.isNumber) ? year : nil
    }

    static func primaryArtist(_ artist: String) -> String {
        let separators = [", ", " & ", " feat. ", " ft. ", " x ", " e "]
        var result = artist
        for separator in separators {
            if let range = result.range(of: separator, options: .caseInsensitive) {
                result = String(result[..<range.lowerBound])
            }
        }
        return result
    }

    private static let variantKeywords: Set<String> = [
        "version", "versao", "remix", "mix", "live", "ao vivo", "acoustic", "acustico", "instrumental",
        "karaoke", "cover", "sped up", "slowed", "edit", "mandarin", "spanish", "english", "demo", "reprise",
    ]

    // Palavras que indicam outra versão da mesma faixa; só penalizam se o título de origem não as tiver.
    private static func variantWords(_ title: String) -> Set<String> {
        let folded = title.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil)
        return variantKeywords.filter { keyword in
            folded.range(of: "\\b\(keyword)\\b", options: .regularExpression) != nil
        }
    }

    static func normalize(_ text: String) -> String {
        text.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil)
            .replacingOccurrences(of: "&", with: "and")
            .unicodeScalars.filter { CharacterSet.alphanumerics.contains($0) }
            .map(String.init).joined()
    }

    static func baseTitle(_ title: String) -> String {
        var result = title.replacingOccurrences(of: "\\s*[\\(\\[][^\\)\\]]*[\\)\\]]", with: "", options: .regularExpression)
        for suffix in [" - Single", " - EP"] where result.hasSuffix(suffix) {
            result = String(result.dropLast(suffix.count))
        }
        if let dash = result.range(of: " - ") { result = String(result[..<dash.lowerBound]) }
        return result.trimmingCharacters(in: .whitespaces)
    }

    static func cleanVideoTitle(_ title: String, author: String) -> String {
        var result = title
        let noise = "official|video|audio|lyric|lyrics|letra|visualizer|remaster|remastered|hd|4k|mv|clipe"
        result = result.replacingOccurrences(
            of: "\\s*[\\(\\[][^\\)\\]]*(\(noise))[^\\)\\]]*[\\)\\]]",
            with: "",
            options: [.regularExpression, .caseInsensitive]
        )
        if let dash = result.range(of: " - ") {
            let left = String(result[..<dash.lowerBound])
            if normalize(left).contains(normalize(author)) || normalize(author).contains(normalize(left)) {
                result = String(result[dash.upperBound...])
            }
        }
        return result.trimmingCharacters(in: .whitespaces)
    }

    static func cleanChannelName(_ author: String) -> String {
        author.replacingOccurrences(of: " - Topic", with: "")
            .replacingOccurrences(of: "VEVO", with: "")
            .trimmingCharacters(in: .whitespaces)
    }
}
