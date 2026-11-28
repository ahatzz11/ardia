import Foundation
import Testing

private func cookie(_ value: String, partition: String? = nil) -> HTTPCookie {
  var properties: [HTTPCookiePropertyKey: Any] = [.name: "sid", .value: value, .domain: "example.com", .path: "/", .secure: "TRUE"]
  if let partition { properties[HTTPCookiePropertyKey("StoragePartition")] = partition }
  return HTTPCookie(properties: properties)!
}

@Test func aPartitionedCookieIsNeverExportedInPlaceOfTheSiteCookieWithTheSameKey() {
  let site = cookie("first-party")
  let framed = cookie("from-a-frame", partition: "https://top.example")
  #expect(WebKitCookieCarry.key(site) == WebKitCookieCarry.key(framed))
  #expect(!WebKitCookieCarry.partitioned(site))
  #expect(WebKitCookieCarry.partitioned(framed))
  for order in [[site, framed], [framed, site]] {
    let approved = WebKitCookieCarry.exported(order, keys: [WebKitCookieCarry.key(site)])
    #expect(approved.map(\.value) == ["first-party"])
    #expect(WebKitCookieCarry.exported(order, keys: nil).map(\.value) == ["first-party"])
  }
}

@Test func aPartitionedCookieAloneExportsNothing() {
  let framed = cookie("from-a-frame", partition: "https://top.example")
  #expect(WebKitCookieCarry.exported([framed], keys: [WebKitCookieCarry.key(framed)]).isEmpty)
  #expect(WebKitCookieCarry.exported([framed], keys: nil).isEmpty)
}

@Test func onlyApprovedKeysAreExported() {
  let site = cookie("first-party")
  let other = HTTPCookie(properties: [.name: "theme", .value: "dark", .domain: "example.com", .path: "/"])!
  #expect(WebKitCookieCarry.exported([site, other], keys: [WebKitCookieCarry.key(site)]).map(\.name) == ["sid"])
  #expect(WebKitCookieCarry.exported([site, other], keys: []).isEmpty)
  #expect(WebKitCookieCarry.exported([site, other], keys: nil).count == 2)
}
