import Foundation
import Security

// MARK: - A autorização do Spotify nas Chaves do macOS

/// Sem certificado pago, cada versão do Discko é outro programa para as Chaves: a nova precisa pedir para ler o que a antiga guardou,
/// e nem consegue apagar. Por isso a chave é sempre regravada em nome da versão que está aberta. Usar fora da thread principal.
enum Vault {
    static var name = "Discko"
    /// Só existe entre uma versão fechar para se atualizar e a nova abrir; só o usuário lê.
    static var bridge = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Discko/passagem")
    private static var slot: [CFString: Any] { [kSecClass: kSecClassGenericPassword, kSecAttrService: name, kSecAttrAccount: "spotify"] }

    static func store(_ t: String?) {
        if ![errSecSuccess, errSecItemNotFound].contains(silently({ SecItemDelete(slot as CFDictionary) })) { // é de outra versão: o programa do macOS consegue apagar
            let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/bin/security"); p.arguments = ["delete-generic-password", "-s", name, "-a", "spotify"]
            p.standardOutput = FileHandle.nullDevice; p.standardError = FileHandle.nullDevice; if (try? p.run()) != nil { p.waitUntilExit() }
        }
        if let t { SecItemAdd(slot.merging([kSecValueData: Data(t.utf8), kSecAttrLabel: "\(name) (Spotify)"]) { $1 } as CFDictionary, nil) }
    }
    static func stored(ask: Bool = true) -> String? {
        if let d = try? Data(contentsOf: bridge), !d.isEmpty { let t = String(decoding: d, as: UTF8.self); store(t); try? FileManager.default.removeItem(at: bridge); return t }
        if let t = silently(read) { return t }
        guard ask, let t = read() else { return nil } // aqui o macOS pergunta, uma vez só
        store(t); return t
    }
    /// Antes de abrir a versão nova.
    static func handOver() {
        guard let t = stored(ask: false) else { return }
        try? FileManager.default.createDirectory(at: bridge.deletingLastPathComponent(), withIntermediateDirectories: true); try? FileManager.default.removeItem(at: bridge)
        if FileManager.default.createFile(atPath: bridge.path, contents: Data(t.utf8), attributes: [.posixPermissions: 0o600]) { store(nil) }
    }
    private static func read() -> String? {
        var r: CFTypeRef?
        return SecItemCopyMatching(slot.merging([kSecReturnData: true]) { $1 } as CFDictionary, &r) == errSecSuccess ? (r as? Data).map { String(decoding: $0, as: UTF8.self) } : nil
    }
    /// Em vez de abrir a janela de senha, só falha.
    private static func silently<T>(_ f: () -> T) -> T { SecKeychainSetUserInteractionAllowed(false); defer { SecKeychainSetUserInteractionAllowed(true) }; return f() }
}
