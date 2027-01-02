import { notFound } from "next/navigation";
import type { Metadata } from "next";
import { ThemeSpace } from "@/components/themespace";
import { findEntry } from "@/lib/find-entry";
export const dynamic = "force-dynamic";
export async function generateMetadata({
  params,
}: {
  params: Promise<{ id: string }>;
}): Promise<Metadata> {
  const entry = await findEntry((await params).id);
  if (!entry) return { title: "Theme not found — ThemeSpace" };
  const title = `${entry.theme.name} — ThemeSpace`,
    description = entry.theme.description;
  return {
    title,
    description,
    openGraph: { title, description, images: [] },
    twitter: { title, description, card: "summary", images: [] },
  };
}
export default async function ThemePage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const entry = await findEntry((await params).id);
  if (!entry) notFound();
  return <ThemeSpace initialView="theme" initialEntry={entry} />;
}
