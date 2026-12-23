import type { LlmProvider } from "@/bindings";

/** Kinds that take a picture on the OpenAI-style chat route. The others have a
 *  route of their own, or only count tokens. */
const CHAT_KINDS = ["openai_compatible", "custom", "openrouter"];

/** Where a picture goes that is sent to this address: nowhere else than this PC
 *  (localhost, 127.x.x.x or ::1, the same as is_loopback_host in
 *  src-tauri/src/net/mod.rs), or to a host. Null if it is no web address. */
export const sentTo = (
  address: string | undefined,
): "thisPc" | { host: string } | null => {
  try {
    const { protocol, hostname, host } = new URL(address ?? "");
    if (protocol !== "http:" && protocol !== "https:") return null;
    return hostname === "localhost" ||
      hostname === "[::1]" ||
      /^127\.\d+\.\d+\.\d+$/.test(hostname)
      ? "thisPc"
      : { host };
  } catch {
    return null;
  }
};

export type ProviderProblem = "kind" | "address" | "off";

/** Why a provider cannot describe pictures, or null if it can. The backend
 *  checks it again. */
export const providerProblem = (
  provider: LlmProvider,
): ProviderProblem | null => {
  if (!CHAT_KINDS.includes(provider.kind)) return "kind";
  if (!sentTo(provider.base_url)) return "address";
  if (provider.enabled === false) return "off";
  return null;
};
