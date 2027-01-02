import { ThemeSpace } from "@/components/themespace";
export const metadata = {
  title: "Explore themes — ThemeSpace",
  description:
    "Find a palette that feels like you. Discover and remix themes for your apps and projects.",
};
export default async function Explore({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(await searchParams))
    if (typeof value === "string") search.set(key, value);
  return <ThemeSpace initialView="explore" initialSearch={String(search)} />;
}
