import test from "node:test";
import { runSwiftTests } from "./swift-testing.mjs";

test("the WebKit cookie export carries only unpartitioned cookies on approved keys", (t) => {
  runSwiftTests(t, "cookie-carry-test", ["../ios/WebKitCookieCarry.swift", "./webkit-cookie-carry.test.swift"]);
});
