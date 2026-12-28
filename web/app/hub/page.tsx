import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Hub — ThemeSpace",
  description: "Change your theme once, and every app in the group changes with it.",
};
export default function Page() {
  return <ThemeSpace initialView="hub" />;
}
