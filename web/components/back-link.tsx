import { ArrowLeft } from "lucide-react";

/** The way back at the top left of a page, named after the page it opens. */
export const BackLink = ({
  to,
  onClick,
}: {
  to: string;
  onClick: () => void;
}) => (
  <button type="button" className="app-back" onClick={onClick}>
    <ArrowLeft size={14} aria-hidden="true" />
    {to}
  </button>
);
