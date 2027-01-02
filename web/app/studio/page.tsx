import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Studio — ThemeSpace",
  description: "Make a theme: colors, fonts and style, with live previews.",
};
export default function Page() {
  return <ThemeSpace initialView="studio" />;
}
