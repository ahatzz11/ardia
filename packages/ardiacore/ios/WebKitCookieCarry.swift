import Foundation

enum WebKitCookieCarry {
  private static let plainKeys: Set<String> = [
    HTTPCookiePropertyKey.name, .value, .domain, .path, .expires, .secure, .version, .port, .discard, .comment, .commentURL, .originURL, .maximumAge,
    .sameSitePolicy, HTTPCookiePropertyKey("HttpOnly"), HTTPCookiePropertyKey("Created"),
  ].reduce(into: []) { $0.insert($1.rawValue) }

  static func partitioned(_ cookie: HTTPCookie) -> Bool {
    guard let keys = cookie.properties?.keys else { return false }
    return keys.contains { !plainKeys.contains($0.rawValue) && $0.rawValue.range(of: "partition", options: [.caseInsensitive, .literal]) != nil }
  }

  static func key(_ cookie: HTTPCookie) -> String {
    "\(cookie.name)\u{1}\(cookie.domain.lowercased())\u{1}\(cookie.path.isEmpty ? "/" : cookie.path)"
  }

  static func exported(_ cookies: [HTTPCookie], keys: Set<String>?) -> [HTTPCookie] {
    let unpartitioned = cookies.filter { !partitioned($0) }
    return keys.map { keys in unpartitioned.filter { keys.contains(key($0)) } } ?? unpartitioned
  }
}
