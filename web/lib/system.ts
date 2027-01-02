import { useSyncExternalStore } from "react";

export type System = "Linux" | "macOS" | "Windows";

/** Runs before the first paint, so nobody sees another system's desktop first. */
export const systemBootstrap = `(()=>{var a=navigator.userAgent;document.documentElement.dataset.system=/Windows/.test(a)?'Windows':/Mac/.test(a)?'macOS':'Linux'})()`;

const read = () => document.documentElement.dataset.system as System;
const never = () => () => {};
/** The computer this page is open on. */
export const useSystem = () =>
  useSyncExternalStore(never, read, (): System => "Linux");
