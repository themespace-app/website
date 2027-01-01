"use client";

import { Download } from "lucide-react";
import { useState } from "react";
import { slugify, type Appearance, type Theme } from "@core/theme";
import { designSystemFiles } from "@core/exporters";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import { BackLink } from "./back-link";
import { ComponentLibrary } from "./component-library";
import { ShadcnPreviewLoader } from "./shadcn-preview-loader";

export type ComponentGalleryKind = "design-system" | "shadcn";

/** Every component in a theme. It's one screen: the components scroll inside it. */
export function ComponentGallery({
  theme,
  mode,
  initialLibrary = "design-system",
  onBack,
}: {
  theme: Theme;
  mode: Appearance;
  initialLibrary?: ComponentGalleryKind;
  onBack: () => void;
}) {
  const [library, setLibrary] = useState(initialLibrary);
  return (
    <div className="theme-page component-page">
      <header className="theme-head">
        <div className="theme-back">
          <BackLink to="Developers" onClick={onBack} />
        </div>
        <div>
          <h1>Components</h1>
          <p>In {theme.name}, from Studio</p>
        </div>
        <div className="theme-actions">
          <button
            className="secondary-button"
            onClick={() => {
              const name = `${slugify(theme.name)}-design-system`;
              downloadBlob(
                `${name}.zip`,
                zipFiles(name, designSystemFiles(theme)),
                "application/zip",
              );
            }}
          >
            <Download size={14} />
            Download design system
          </button>
        </div>
      </header>
      <div className="explore-bar">
        <div className="explore-tabs" role="group" aria-label="Library">
          {(
            [
              ["design-system", "Design system"],
              ["shadcn", "shadcn/ui"],
            ] as const
          ).map(([id, name]) => (
            <button
              key={id}
              aria-pressed={library === id}
              onClick={() => setLibrary(id)}
            >
              {name}
            </button>
          ))}
        </div>
      </div>
      {library === "shadcn" ? (
        <ShadcnPreviewLoader theme={theme} mode={mode} />
      ) : (
        <ComponentLibrary theme={theme} mode={mode} />
      )}
    </div>
  );
}
