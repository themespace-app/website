import { Heart } from "lucide-react";
import Link from "next/link";

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <p>
        Made with
        <Heart size={14} aria-label="love" role="img" />
        by
        <a
          href="https://hashimkarim.com"
          target="_blank"
          rel="noopener noreferrer"
        >
          Hashim
        </a>
      </p>
      <nav aria-label="About this site">
        <a
          href="https://github.com/themespace-app"
          target="_blank"
          rel="noopener noreferrer"
        >
          GitHub
        </a>
        <Link href="/credits" prefetch={false}>
          Credits
        </Link>
        <Link href="/privacy" prefetch={false}>
          Privacy
        </Link>
      </nav>
    </footer>
  );
}
