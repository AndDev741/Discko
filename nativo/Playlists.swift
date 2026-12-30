import AppKit

/// O que veio ao abrir uma playlist, um álbum ou um artista.
enum Fetch { case rows([Info], total: Int, next: Int?), login, foreign, offline }

/// Uma coleção para folhear: playlists, curtidas, artistas...
struct Crate {
    let id, title: String, items: [Info]
    /// Playlists na ordem do Spotify, com as pastas: {folder, id} abre, {end} fecha.
    var order: [Info] = []
}

/// Tudo que o Spotifast já guarda neste Mac: playlists, início, curtidas e histórico. Sem login e sem rede.
final class Playlists {
    private let caches = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("me.paolino.spotifast")
    private let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("me.paolino.spotifast")
    private let queue = DispatchQueue(label: "discko.caixas", qos: .utility)
    private var asked = -1000.0
    // só na fila
    private var stamps: [String: Date] = [:], crates: [String: Crate] = [:], heard: [String: [String: [(Double, String, String)]]] = [:], rank: [String] = [], root: [Any] = []
    // só na principal
    private var index: [String: [(Double, String, String)]] = [:]
    /// Artista e álbum de cada faixa conhecida, para abrir a página deles.
    private var homes: [String: (artist: String?, album: String?)] = [:], houses: [String: [String: (artist: String?, album: String?)]] = [:]
    func home(_ title: String, _ seconds: Double, cutBy artist: String? = nil) -> (track: String, artist: String?, album: String?)? { id(title, seconds, cutBy: artist).map { ("spotify:track:" + $0, homes[$0]?.artist, homes[$0]?.album) } }

    /// Trocou o idioma: relê tudo, porque "32 músicas" já vem escrito.
    func forget() { asked = -1000; queue.async { self.stamps = [:] } }
    /// Olha no máximo a cada 20 s e só relê o arquivo que mudou.
    func changed(_ done: @escaping ([Crate]) -> Void) {
        let t = CACurrentMediaTime(); guard t - asked > 20 else { return }
        asked = t
        queue.async { [self] in
            var news = false
            func read(_ name: String, _ url: URL?, _ use: (Any) -> Void) {
                guard let url, stamps[name] != date(url), let d = try? Data(contentsOf: url), let j = try? JSONSerialization.jsonObject(with: d) else { return }
                stamps[name] = date(url); news = true; use(j)
            }
            autoreleasepool {
                read("sessao", support.appendingPathComponent("session.json")) { j in
                    let r = (j as? Info)?["recent_contexts"] as? [String] ?? [], t = ((j as? Info)?["rootlist"] as? Info)?["entries"] as? [Any] ?? []
                    news = r != rank || !(t as NSArray).isEqual(to: root); rank = r; root = t
                }
                read("lista", newest("library")) { put("playlists", "Playlists", ($0 as? Info)?["data"] as? [Info]) }
                read("curtidas", newest("liked-songs")) { j in
                    let t = ((j as? Info)?["items"] as? [Info] ?? []).compactMap { $0["track"] as? Info }; put("curtidas", "Curtidas", t); learn("curtidas", t)
                }
                read("historico", support.appendingPathComponent("history.json")) { j in
                    let t = (j as? [Info] ?? []).compactMap { $0["track"] as? Info }; put("recentes", "Recentes", t); learn("historico", t)
                }
                read("inicio", newest("home")) { j in
                    guard let h = (j as? Info)?["data"] as? Info else { return }
                    func rows(_ k: String) -> [Info] { h[k] as? [Info] ?? [] }
                    put("voce", "Pra você", rows("made_for_you") + rows("top_mixes")); put("mais", "Mais ouvidas", rows("top_tracks")); learn("mais", rows("top_tracks"))
                    put("artistas", "Artistas", rows("top_artists")); put("novos", "Lançamentos", rows("new_releases"))
                    put("podcasts", "Podcasts", (h["podcasts"] as? [[Any]] ?? []).compactMap { $0.first as? Info })
                }
            }
            guard news else { return }
            let order = Dictionary(rank.enumerated().map { ($1, $0) }, uniquingKeysWith: min)
            let all = ["recentes", "playlists", "voce", "mais", "artistas", "curtidas", "novos", "podcasts"].compactMap { crates[$0] }.filter { !$0.items.isEmpty }.map { c -> Crate in
                guard c.id == "playlists" else { return c } // usadas há pouco vêm primeiro
                func place(_ x: (offset: Int, element: Info)) -> Int { order[x.element["uri"] as? String ?? ""] ?? 1000 + x.offset }
                return Crate(id: c.id, title: c.title, items: c.items.enumerated().sorted { place($0) < place($1) }.map(\.element), order: ordered(c.items))
            }
            let known = heard.values.reduce(into: [String: [(Double, String, String)]]()) { $0.merge($1) { $0 + $1 } }
            let doors = houses.values.reduce(into: [:]) { $0.merge($1) { a, _ in a } }
            DispatchQueue.main.async { self.index = known; self.homes = doors; done(all) }
        }
    }
    /// Faixas que o Spotifast já baixou desta playlist. nil: ele nunca abriu ela.
    func tracks(_ id: String, _ done: @escaping (Fetch?) -> Void) {
        queue.async { [caches] in
            func json(_ u: URL) -> Any? { (try? Data(contentsOf: u)).flatMap { try? JSONSerialization.jsonObject(with: $0) } }
            var out: Fetch?
            autoreleasepool {
                for dir in (try? FileManager.default.contentsOfDirectory(at: caches.appendingPathComponent("playlists"), includingPropertiesForKeys: nil)) ?? [] {
                    guard let m = json(dir.appendingPathComponent(id + ".manifest.json")) as? Info, let n = m["data_file"] as? Int64, let l = json(dir.appendingPathComponent("\(id).rows.\(String(n, radix: 16))")) as? [Info] else { continue }
                    let rows = l.compactMap { ($0["item"] as? Info ?? $0["track"] as? Info).flatMap(Self.item) }
                    out = .rows(rows, total: m["total"] as? Int ?? rows.count, next: m["next_offset"] as? Int); break
                }
            }
            DispatchQueue.main.async { done(out) }
        }
    }
    private func ordered(_ items: [Info]) -> [Info] {
        guard !root.isEmpty else { return [] }
        var left = Dictionary(items.map { ($0["uri"] as? String ?? "", $0) }, uniquingKeysWith: { a, _ in a }), out: [Info] = []
        for e in root {
            if e as? String == "FolderEnd" { out.append(["end": true]) }
            else if let f = (e as? Info)?["FolderStart"] as? Info { out.append(["folder": f["name"] as? String ?? tr("Pasta"), "id": f["id"] as? String ?? ""]) }
            else if let u = (e as? Info)?["Playlist"] as? String, let i = left.removeValue(forKey: u) { out.append(i) }
        }
        return items.filter { left[$0["uri"] as? String ?? ""] != nil } + out // as que ainda não têm lugar vêm primeiro
    }
    /// Código da faixa no Spotify pelo título e duração, para achar a letra que o Spotifast já baixou.
    /// Com o artista, aceita também a faixa encurtada pelo DJ.
    func id(_ title: String, _ seconds: Double, cutBy artist: String? = nil) -> String? {
        let l = index[title.lowercased()] ?? []; if let x = l.first(where: { abs($0.0 - seconds) < 1.5 }) { return x.1 }
        guard let a = artist?.lowercased() else { return nil }
        return l.filter { $0.0 > seconds && $0.0 - seconds < 60 && !$0.2.isEmpty && a.hasPrefix($0.2) }.min { $0.0 < $1.0 }?.1
    }

    private func date(_ u: URL) -> Date { (try? FileManager.default.attributesOfItem(atPath: u.path))?[.modificationDate] as? Date ?? .distantPast }
    private func newest(_ dir: String) -> URL? {
        ((try? FileManager.default.contentsOfDirectory(at: caches.appendingPathComponent(dir), includingPropertiesForKeys: nil)) ?? []).filter { $0.pathExtension == "json" }.max { date($0) < date($1) }
    }
    private func learn(_ from: String, _ tracks: [Info]) {
        var out: [String: [(Double, String, String)]] = [:]
        for t in tracks { if let n = t["name"] as? String, let i = t["id"] as? String, let d = t["duration_ms"] as? Double { out[n.lowercased(), default: []].append((d / 1000, i, ((t["artists"] as? [Info])?.first?["name"] as? String ?? "").lowercased())) } }
        heard[from] = out
        houses[from] = Dictionary(tracks.compactMap { t in
            func link(_ kind: String, _ x: Info?) -> String? { (x?["id"] as? String).flatMap { $0.range(of: "^[A-Za-z0-9]{22}$", options: .regularExpression) == nil ? nil : "spotify:\(kind):\($0)" } }
            return (t["id"] as? String).map { ($0, (link("artist", (t["artists"] as? [Info])?.first), link("album", t["album"] as? Info))) }
        }, uniquingKeysWith: { a, _ in a })
    }
    private func put(_ id: String, _ title: String, _ rows: [Info]?) {
        var seen = Set<String>()
        crates[id] = Crate(id: id, title: title, items: (rows ?? []).compactMap(Self.item).filter { seen.insert($0["uri"] as? String ?? "").inserted })
    }
    /// Uma capa a partir de como o Spotify descreve música, álbum, artista, playlist ou podcast.
    static func item(_ r: Info) -> Info? {
        guard let uri = r["uri"] as? String, let name = r["name"] as? String, !name.isEmpty else { return nil }
        let kind = uri.split(separator: ":").dropFirst().first.map(String.init) ?? "", album = r["album"] as? Info
        let pics = (r["images"] ?? album?["images"]) as? [Info] ?? [], wide = { (i: Info) in i["width"] as? Int ?? 0 }
        let fit = pics.filter { wide($0) >= 300 }.min { wide($0) < wide($1) } ?? pics.max { wide($0) < wide($1) }
        let who = (r["artists"] as? [Info] ?? []).compactMap { $0["name"] as? String }.joined(separator: ", "), under: String
        switch kind {
        case "playlist": under = ((r["items"] as? Info)?["total"] as? Int).map { $0 == 0 ? "" : $0 == 1 ? tr("1 música") : tr("%@ músicas", $0) } ?? "Playlist"
        case "artist": under = tr("Artista")
        case "show": under = r["publisher"] as? String ?? "Podcast"
        case "album": under = tr("Álbum · %@", who)
        default: under = who
        }
        return ["uri": uri, "title": name, "album": album?["name"] as? String ?? name, "artist": under, "art": fit?["url"] as? String ?? "", "kind": kind, "ms": r["duration_ms"] as? Int ?? 0]
    }
}

/// "https://open.spotify.com/intl-pt/album/abc?si=…" ou "spotify:album:abc" → "spotify:album:abc"
func spotifyLink(_ t: String) -> String? {
    let t = t.trimmingCharacters(in: .whitespacesAndNewlines)
    if let m = t.wholeMatch(of: #/spotify:(track|album|artist|playlist|show):([A-Za-z0-9]+)/#) { return "spotify:\(m.1):\(m.2)" }
    if let m = t.wholeMatch(of: #/https?:\/\/open\.spotify\.com\/(?:intl-[a-z-]+\/)?(track|album|artist|playlist|show)\/([A-Za-z0-9]+)(?:[?#\/].*)?/#) { return "spotify:\(m.1):\(m.2)" }
    return nil
}
