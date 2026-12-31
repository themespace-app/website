import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Developers FAQ — ThemeSpace",
  description:
    "Questions about putting ThemeSpace's theme picker in your app: themes, colors, going online, signing in and the hub.",
};
export default function Page() {
  return <ThemeSpace initialView="developers" initialApp="faq" />;
}
