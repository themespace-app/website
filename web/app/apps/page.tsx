import { ThemeSpace } from "@/components/themespace";
import { findGiven } from "@/lib/find-entry";
import { readPicked } from "@/lib/views";
export const metadata = {
  title: "Apps — ThemeSpace",
  description:
    "Plugins, theme files and the hub: every way to use a theme in your apps.",
};
type Props = {
  searchParams: Promise<{
    theme?: string | string[];
    apps?: string | string[];
  }>;
};
export default async function Page({ searchParams }: Props) {
  const { theme, apps } = await searchParams;
  const given = await findGiven(theme);
  return (
    <ThemeSpace
      initialView="apps"
      initialGiven={given}
      initialPicked={readPicked(apps)}
    />
  );
}
