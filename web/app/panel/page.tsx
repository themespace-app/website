import { NativePanelDemo, PanelDemo } from "@/components/panel-demo";
import "../../../core/js/src/styles.css";

export const metadata = {
  title: "The theme panel — ThemeSpace",
  robots: { index: false },
};
/** Shown inside Developers, where its theme can't reach the rest of the site. */
export default async function Page({
  searchParams,
}: {
  searchParams: Promise<{ native?: string }>;
}) {
  const { native } = await searchParams;
  return native === "egui" || native === "gpui" ? (
    <NativePanelDemo native={native} />
  ) : (
    <PanelDemo />
  );
}
