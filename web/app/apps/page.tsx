import { ThemeSpace } from "@/components/themespace";
import { findGiven } from "@/lib/find-entry";
export const metadata = {
  title: "Apps — ThemeSpace",
  description:
    "Plugins, theme files and the hub: every way to use a theme in your apps.",
};
type Props = { searchParams: Promise<{ theme?: string | string[] }> };
export default async function Page({ searchParams }: Props) {
  const given = await findGiven((await searchParams).theme);
  return <ThemeSpace initialView="apps" initialGiven={given} />;
}
