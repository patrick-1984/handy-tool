import { describe, expect, test } from "bun:test";
import type { TFunction } from "i18next";
import { buildSearchIndex } from "./settingsSearch";
import type { ShortcutBinding } from "@/bindings";
import type { OSType } from "./utils/keyboard";

const t = ((key: string) => key) as unknown as TFunction;
const pin: ShortcutBinding = {
  id: "pin_picture",
  name: "Take a picture",
  description: "",
  default_binding: "",
  current_binding: "",
};
const titles = (os: OSType, on: boolean) =>
  buildSearchIndex(
    t,
    [{ id: "general", labelKey: "sidebar.general", group: null }],
    os,
    { pin_picture: pin },
    false,
    on ? ["pin_picture"] : [],
  ).map((e) => e.title);

const SHORTCUT = "settings.general.shortcut.bindings.pin_picture.name";
const SWITCH = "settings.videoCapture.enabled.label";

// Rules VCAP-018 and VCAP-023.
describe("searching for Video capture", () => {
  test("the shortcut is found only on Windows and while Video capture is on", () => {
    expect(titles("windows", true)).toContain(SHORTCUT);
    expect(titles("windows", false)).not.toContain(SHORTCUT);
    expect(titles("macos", true)).not.toContain(SHORTCUT);
    expect(titles("linux", true)).not.toContain(SHORTCUT);
  });

  test("the switch is found on Windows only", () => {
    expect(titles("windows", false)).toContain(SWITCH);
    expect(titles("macos", false)).not.toContain(SWITCH);
    expect(titles("linux", false)).not.toContain(SWITCH);
  });
});
