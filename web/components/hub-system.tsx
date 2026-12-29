import type { Appearance } from "@core/theme";
import {
  BatteryMedium,
  Minus,
  Moon,
  Square,
  Sun,
  Volume2,
  Wifi,
  X,
} from "lucide-react";
import { nameOf } from "@/lib/hub-demo";
import { AppLogo } from "./app-logo";
import { Apple, Windows } from "./system-marks";

/* Everything for all three systems is here, and hub.css shows what belongs to the
   visitor's. The server doesn't know which that is. */

/** The top bar, menu bar or taskbar, and the dock. */
export function SystemBar({
  open,
  front,
  raise,
  mode,
  flip,
}: {
  /** In the order of the dock. */
  open: string[];
  front: string;
  raise: (id: string) => void;
  mode: Appearance;
  flip: () => void;
}) {
  const other = `Switch the desktop to ${mode === "dark" ? "light" : "dark"}`;
  const called = (id: string) => (id === "hub" ? "ThemeSpace hub" : nameOf(id));
  return (
    <>
      <div className="hub-desk-bar">
        <span className="hub-spaces" aria-hidden="true">
          <i />
          <i />
          <i />
        </span>
        <span className="hub-menus" aria-hidden="true">
          <Apple />
          <b>{called(front)}</b>
          <span>File</span>
          <span>Edit</span>
          <span>View</span>
          <span>Window</span>
        </span>
        <span className="hub-clock">
          <span>Saturday</span> <span>20:14</span>
        </span>
        <span className="hub-status" aria-hidden="true">
          <Wifi size={15} />
          <Volume2 size={15} />
          <BatteryMedium size={17} />
        </span>
        <button
          className="icon-button hub-flip"
          aria-label={other}
          title={other}
          onClick={flip}
        >
          {mode === "dark" ? <Moon size={15} /> : <Sun size={15} />}
        </button>
      </div>
      <div className="hub-dock" role="group" aria-label="Open apps">
        <span aria-hidden="true">
          <Windows />
        </span>
        {open.map((id) => (
          <button
            key={id}
            aria-label={`Bring ${called(id)} to the front`}
            title={called(id)}
            data-front={id === front || undefined}
            onClick={() => raise(id)}
          >
            <AppLogo id={id === "hub" ? "websites" : id} />
          </button>
        ))}
      </div>
    </>
  );
}

/** A window's own buttons. They're part of the picture. */
export const WindowKeys = () => (
  <span className="hub-win-keys" aria-hidden="true">
    <i>
      <Minus size={13} />
    </i>
    <i>
      <Square size={10} />
    </i>
    <i>
      <X size={13} />
    </i>
  </span>
);

/** Each system's classic wallpaper, drawn. */
export const Wallpaper = () => (
  <>
    {/* Linux: aubergine and orange, folded like paper */}
    <svg
      className="hub-wall"
      data-for="Linux"
      viewBox="0 0 1200 660"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="hub-fold" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="var(--from)" />
          <stop offset=".55" stopColor="var(--by)" />
          <stop offset="1" stopColor="var(--to)" />
        </linearGradient>
      </defs>
      <path fill="url(#hub-fold)" d="M0 0h1200v660H0Z" />
      <path fill="#fff" fillOpacity=".05" d="M0 0h520L0 420Z" />
      <path fill="#000" fillOpacity=".1" d="M520 0h400L300 660H0V420Z" />
      <path fill="#fff" fillOpacity=".06" d="M920 0h280v210L640 660H300Z" />
      <path fill="#000" fillOpacity=".07" d="M0 420 300 660H0Z" />
      <path fill="#fff" fillOpacity=".07" d="M1200 210v450H640Z" />
    </svg>
    {/* Windows: a green hill under a blue sky */}
    <svg
      className="hub-wall"
      data-for="Windows"
      viewBox="0 0 1200 660"
      preserveAspectRatio="xMidYMax slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="hub-sky" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="var(--from)" />
          <stop offset=".75" stopColor="var(--to)" />
        </linearGradient>
        <linearGradient id="hub-hill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="var(--hill)" />
          <stop offset="1" stopColor="var(--foot)" />
        </linearGradient>
        <filter id="hub-soft" x="-20%" y="-50%" width="140%" height="200%">
          <feGaussianBlur stdDeviation="9" />
        </filter>
      </defs>
      <path fill="url(#hub-sky)" d="M0 0h1200v660H0Z" />
      <g fill="var(--cloud)" filter="url(#hub-soft)">
        <path d="M-40 70c60-40 110-10 150-30s120-20 150 10 90 0 120 30-60 40-130 34-90 26-160 14-150-18-130-58Z" />
        <path d="M430 30c50-30 100-6 140-20s110 0 130 24 80 10 60 34-120 20-170 14-170-10-160-52Z" />
        <path d="M820 60c60-44 120-20 170-34s130-10 160 20 90 0 90 40-110 34-190 26-260 0-230-52Z" />
        <path d="M-30 250c50-24 90-4 120-14s80 6 90 24-50 28-100 22-120-4-110-32Z" />
      </g>
      <path
        fill="var(--far)"
        d="M0 430c120-34 260-40 420-18s480 40 780-34v282H0Z"
      />
      <path
        fill="url(#hub-hill)"
        d="M0 500C220 420 420 400 640 440s380 70 560 40v180H0Z"
      />
    </svg>
    {/* macOS: blue water, with light through it */}
    <svg
      className="hub-wall"
      data-for="macOS"
      viewBox="0 0 1200 660"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="hub-water" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="var(--from)" />
          <stop offset="1" stopColor="var(--to)" />
        </linearGradient>
        <linearGradient id="hub-light" x1="0" y1="0" x2="1" y2="0">
          <stop offset="0" stopColor="var(--shine)" stopOpacity=".75" />
          <stop offset="1" stopColor="var(--shine)" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path fill="url(#hub-water)" d="M0 0h1200v660H0Z" />
      <g fill="url(#hub-light)">
        <path d="M0 40C260 170 520 0 800 60s320 60 400 20v90C1040 240 900 90 680 130S240 250 0 150Z" />
        <path d="M0 230c180 90 420 40 620-20s420 10 580-50v60c-200 90-380 20-560 80S200 420 0 330Z" />
        <path d="M0 640C300 470 560 620 800 560s300-60 400-130v50c-140 100-260 80-420 130s-480 20-780 50Z" />
      </g>
    </svg>
  </>
);
