import type { ReactNode } from "react";

export type IconCategory =
  | "folder"
  | "image"
  | "pdf"
  | "document"
  | "audio"
  | "video"
  | "archive"
  | "code"
  | "file";

const EXTENSIONS: Record<string, IconCategory> = {
  png: "image",
  jpg: "image",
  jpeg: "image",
  gif: "image",
  svg: "image",
  webp: "image",
  bmp: "image",
  ico: "image",
  pdf: "pdf",
  doc: "document",
  docx: "document",
  odt: "document",
  rtf: "document",
  txt: "document",
  md: "document",
  mp3: "audio",
  wav: "audio",
  flac: "audio",
  ogg: "audio",
  m4a: "audio",
  mp4: "video",
  mkv: "video",
  avi: "video",
  mov: "video",
  webm: "video",
  zip: "archive",
  tar: "archive",
  gz: "archive",
  bz2: "archive",
  xz: "archive",
  "7z": "archive",
  rar: "archive",
  rs: "code",
  js: "code",
  ts: "code",
  tsx: "code",
  jsx: "code",
  py: "code",
  c: "code",
  cpp: "code",
  h: "code",
  java: "code",
  go: "code",
  css: "code",
  html: "code",
  json: "code",
  toml: "code",
  yml: "code",
  yaml: "code",
  sh: "code",
};

export function iconCategory(name: string, isDirectory: boolean): IconCategory {
  if (isDirectory) return "folder";
  const dot = name.lastIndexOf(".");
  if (dot <= 0) return "file";
  return EXTENSIONS[name.slice(dot + 1).toLowerCase()] ?? "file";
}

const PAGE = "M4.5 1.5h5l3 3v10h-8z";
const FOLD = "M9.5 1.5v3h3";
const FOLDER = "M1.5 4a1 1 0 0 1 1-1h3.2l1.4 2H13a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H2.5a1 1 0 0 1-1-1V4z";

const GLYPHS: Record<IconCategory, ReactNode> = {
  folder: null,
  file: null,
  image: (
    <>
      <circle cx="7" cy="7.5" r="1.3" />
      <path d="M5 11l2-2 1.5 1.5L10 9l1.5 2z" />
    </>
  ),
  pdf: (
    <text
      x="8"
      y="11.3"
      fontSize="4.5"
      fontWeight="600"
      textAnchor="middle"
      fill="currentColor"
      stroke="none"
      fontFamily="sans-serif"
    >
      PDF
    </text>
  ),
  document: <path d="M6 8h4M6 10.5h4" />,
  audio: (
    <>
      <circle cx="6.5" cy="11" r="1.5" />
      <path d="M8 11V5.5l3 1" />
    </>
  ),
  video: <path d="M6.5 5.5l4.5 2.5-4.5 2.5z" />,
  archive: <path d="M8 5v1.5M8 8v1.5M8 11v1.5" />,
  code: <path d="M6.5 7L5 8.5 6.5 10M9.5 7L11 8.5 9.5 10" />,
};

export function FileIcon({ name, isDirectory }: { name: string; isDirectory: boolean }) {
  const category = iconCategory(name, isDirectory);
  return (
    <svg
      className={`icon ${category}`}
      viewBox="0 0 16 16"
      width="16"
      height="16"
      aria-hidden="true"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {category === "folder" ? (
        <path d={FOLDER} />
      ) : (
        <>
          <path d={PAGE} />
          <path d={FOLD} />
          {GLYPHS[category]}
        </>
      )}
    </svg>
  );
}
