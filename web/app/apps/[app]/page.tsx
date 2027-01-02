import { notFound } from "next/navigation";
import type { Metadata } from "next";
import { ThemeSpace } from "@/components/themespace";
import { findApp, websites } from "@/lib/apps";
import { findGiven } from "@/lib/find-entry";

type Props = {
  params: Promise<{ app: string }>;
  searchParams: Promise<{ theme?: string | string[] }>;
};
const nameOf = (id: string) =>
  id === websites ? "any website" : findApp(id)?.name;
export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { app } = await params;
  if (app === "faq")
    return {
      title: "Apps FAQ — ThemeSpace",
      description:
        "Questions about getting a theme into your apps: the hub, plugins, theme files and the browser extension.",
    };
  const name = nameOf(app);
  return name
    ? {
        title: `Themes for ${name} — ThemeSpace`,
        description: `Ways to use a ThemeSpace theme in ${name}.`,
      }
    : {};
}
export default async function Page({ params, searchParams }: Props) {
  const { app } = await params;
  if (app !== "faq" && !nameOf(app)) notFound();
  const given = await findGiven((await searchParams).theme);
  return (
    <ThemeSpace initialView="apps" initialApp={app} initialGiven={given} />
  );
}
