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
  const name = nameOf((await params).app);
  return name
    ? {
        title: `Themes for ${name} — ThemeSpace`,
        description: `Ways to use a ThemeSpace theme in ${name}.`,
      }
    : {};
}
export default async function Page({ params, searchParams }: Props) {
  const { app } = await params;
  if (!nameOf(app)) notFound();
  const given = await findGiven((await searchParams).theme);
  return (
    <ThemeSpace initialView="apps" initialApp={app} initialGiven={given} />
  );
}
