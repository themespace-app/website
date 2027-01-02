import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Hub — ThemeSpace",
  description:
    "One theme for all your apps. Group them, change one, and the rest follow.",
};
export default function Page() {
  return <ThemeSpace initialView="hub" />;
}
