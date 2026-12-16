export type Os = "macos" | "windows" | "linux" | "android" | "web";
export type Form = "desktop" | "tablet" | "phone";
export type Chrome = "own" | "desktop" | "mac" | "android" | "none";

type Given = { os?: string; form?: string };

const android = (window as unknown as { __FORM_PLATFORM__?: Given }).__FORM_PLATFORM__;
const chrome = (window as unknown as { __FORMTRAY_CHROME__?: Given }).__FORMTRAY_CHROME__;

export const OS: Os = android?.os === "android" ? "android" : chrome?.os === "macos" || chrome?.os === "windows" || chrome?.os === "linux" ? chrome.os : "web";
export const ANDROID = OS === "android";
export const MAC = OS === "macos" || (OS === "web" && /Mac/.test(navigator.platform));

export function form(): Form {
  const now = (window as unknown as { __FORM_PLATFORM__?: Given }).__FORM_PLATFORM__?.form;
  return now === "tablet" || now === "phone" ? now : "desktop";
}

export function chromeKind(): Chrome {
  const given = document.documentElement.dataset.chrome;
  return given === "own" || given === "desktop" || given === "mac" || given === "android" ? given : "none";
}
