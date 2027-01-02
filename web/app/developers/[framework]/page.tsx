import { notFound } from "next/navigation";
import type { Metadata } from "next";
import { ThemeSpace } from "@/components/themespace";
import { findFramework } from "@/lib/frameworks";

type Props = { params: Promise<{ framework: string }> };
export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const name = findFramework((await params).framework)?.name;
  return name
    ? {
        title: `A theme picker for ${name} — ThemeSpace`,
        description: `Add ThemeSpace's theme picker to an app made with ${name}.`,
      }
    : {};
}
export default async function Page({ params }: Props) {
  const { framework } = await params;
  if (!findFramework(framework)) notFound();
  return <ThemeSpace initialView="developers" initialApp={framework} />;
}
