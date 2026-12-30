import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Developers — ThemeSpace",
  description:
    "A theme picker for your app: React, Next.js, Vue, Svelte, Angular, Solid, plain HTML, Electron, Tauri, egui and GPUI.",
};
export default function Page() {
  return <ThemeSpace initialView="developers" />;
}
