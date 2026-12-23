import { describe, expect, test } from "bun:test";
import { providerProblem, sentTo } from "./describeProviders";
import type { LlmProvider } from "@/bindings";

const provider = (over: Partial<LlmProvider>): LlmProvider => ({
  id: "p",
  name: "P",
  kind: "openai_compatible",
  model: "m",
  enabled: true,
  base_url: "http://127.0.0.1:1234/v1",
  ...over,
});

// Rule VN-021: Handy asks only the API the user chose, and says where that is.
describe("who may describe a picture", () => {
  test("any provider with an OpenAI-style address, here or elsewhere", () => {
    for (const kind of ["openai_compatible", "custom", "openrouter"])
      for (const base_url of [
        "http://127.0.0.1:1234/v1",
        "http://192.168.1.20:1234/v1",
        "https://api.openai.com/v1",
      ])
        expect([
          kind,
          base_url,
          providerProblem(provider({ kind, base_url })),
        ]).toEqual([kind, base_url, null]);
  });

  test("a provider that cannot be chosen says why", () => {
    for (const kind of [
      "anthropic",
      "gemini",
      "openai_local",
      "apple_intelligence",
      "a kind of a later version",
    ])
      expect([kind, providerProblem(provider({ kind }))]).toEqual([
        kind,
        "kind",
      ]);
    for (const base_url of [undefined, "", "my-pc:1234/v1", "file:///c:/x"])
      expect([base_url, providerProblem(provider({ base_url }))]).toEqual([
        base_url,
        "address",
      ]);
    expect(providerProblem(provider({ enabled: false }))).toBe("off");
  });
});

describe("where the pictures go", () => {
  test("only localhost, 127.x.x.x and ::1 are this PC", () => {
    for (const url of [
      "http://localhost:11434/v1",
      "http://LOCALHOST/v1",
      "http://127.0.0.1:1234/v1",
      "https://127.8.9.1/",
      "http://[::1]:8000/v1",
    ])
      expect([url, sentTo(url)]).toEqual([url, "thisPc"]);
  });

  test("any other address is named by its host, whatever stands around it", () => {
    for (const [url, host] of [
      ["https://openrouter.ai/api/v1", "openrouter.ai"],
      ["http://192.168.1.20:1234/v1", "192.168.1.20:1234"],
      ["http://my-pc:1234/v1", "my-pc:1234"],
      ["http://0.0.0.0:1234/v1", "0.0.0.0:1234"],
      ["http://127.0.0.1.example.com/v1", "127.0.0.1.example.com"],
      ["http://localhost.example.com/v1", "localhost.example.com"],
      ["http://user@example.com/127.0.0.1", "example.com"],
      ["http://127.0.0.1:80@example.com/v1", "example.com"],
      [" https://example.com/v1 ", "example.com"],
    ])
      expect([url, sentTo(url)]).toEqual([url, { host }]);
  });

  test("no address, nothing to say", () => {
    for (const url of ["localhost:1234/v1", "ftp://example.com", "", undefined])
      expect([url, sentTo(url)]).toEqual([url, null]);
  });
});
