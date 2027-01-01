"use client";
import { ChevronDown } from "lucide-react";
import type { ReactNode } from "react";

export type Question = { about: string; name: string; answer: ReactNode };

/** In the top right corner of every page that has questions. */
export const FaqButton = ({ onFaq }: { onFaq: () => void }) => (
  <button className="secondary-button faq-button" onClick={onFaq}>
    FAQ
  </button>
);

/** Every question, by what it's about. One is open at a time. */
export function Questions({
  questions,
  first,
}: {
  questions: Question[];
  /** What someone came from: its questions are on top, and the first is open. */
  first?: string;
}) {
  const all = [...new Set(questions.map(({ about }) => about))].toSorted(
    (x, y) => Number(y === first) - Number(x === first),
  );
  return all.map((about) => (
    <section key={about} className="dev-faq">
      <h2>{about}</h2>
      <div className="app-more">
        {questions
          .filter((one) => one.about === about)
          .map(({ name, answer }, i) => (
            <details key={name} name="faq" open={about === first && !i}>
              <summary>
                {name}
                <ChevronDown size={16} aria-hidden="true" />
              </summary>
              <div>{answer}</div>
            </details>
          ))}
      </div>
    </section>
  ));
}
