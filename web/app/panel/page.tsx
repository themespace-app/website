import { PanelDemo } from "@/components/panel-demo";
import "../../../core/js/src/styles.css";

export const metadata = {
  title: "The React panel — ThemeSpace",
  robots: { index: false },
};
/** Shown inside Developers, where its theme can't reach the rest of the site. */
export default function Page() {
  return <PanelDemo />;
}
