import type { ItemView } from "./api";

/** File-type categories used to group a space. Order here is the display order. */
export interface FileCategory {
  id: string;
  label: string;
  color: string;
  extensions: string[];
}

export const CATEGORIES: FileCategory[] = [
  { id: "folder", label: "Ordner", color: "#e8b84a", extensions: [] },
  { id: "pdf", label: "PDF", color: "#d6453d", extensions: ["pdf"] },
  {
    id: "document",
    label: "Dokumente",
    color: "#2f62c8",
    extensions: ["doc", "docx", "docm", "dot", "dotx", "odt", "rtf", "txt", "md", "pages", "tex", "log"],
  },
  {
    id: "spreadsheet",
    label: "Tabellen",
    color: "#1d8f4e",
    extensions: ["xls", "xlsx", "xlsm", "xlsb", "xlt", "xltx", "ods", "csv", "tsv", "numbers"],
  },
  {
    id: "presentation",
    label: "Präsentationen",
    color: "#d2632b",
    extensions: ["ppt", "pptx", "pptm", "pps", "ppsx", "pot", "potx", "odp", "key"],
  },
  {
    id: "image",
    label: "Bilder & Grafiken",
    color: "#a35bd6",
    extensions: [
      "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp", "heic", "heif", "svg", "ico",
      "raw", "cr2", "nef", "dng", "psd", "ai", "eps", "xcf", "vsd", "vsdx", "drawio",
    ],
  },
  {
    id: "video",
    label: "Videos",
    color: "#c2410c",
    extensions: ["mp4", "mov", "avi", "mkv", "wmv", "webm", "m4v", "mpg", "mpeg", "flv"],
  },
  {
    id: "audio",
    label: "Audio",
    color: "#0e7490",
    extensions: ["mp3", "wav", "flac", "aac", "m4a", "ogg", "wma", "opus", "aiff"],
  },
  { id: "mail", label: "E-Mails", color: "#0f6cbd", extensions: ["msg", "eml", "emlx", "mbox", "oft", "pst", "ics", "vcf"] },
  {
    id: "archive",
    label: "Archive",
    color: "#8a6d3b",
    extensions: ["zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "xz", "zst", "iso", "cab"],
  },
  {
    id: "code",
    label: "Code & Daten",
    color: "#3178c6",
    extensions: [
      "py", "ipynb", "ts", "tsx", "js", "jsx", "mjs", "json", "yaml", "yml", "toml", "xml", "html", "htm", "css",
      "scss", "rs", "go", "java", "kt", "c", "h", "cpp", "hpp", "cs", "rb", "php", "sh", "ps1", "bat", "cmd",
      "sql", "r", "m", "ini", "cfg", "conf", "env", "db", "sqlite", "parquet",
    ],
  },
  {
    id: "app",
    label: "Programme & Verknüpfungen",
    color: "#6b7a8f",
    extensions: ["exe", "msi", "lnk", "url", "appref-ms", "dll", "jar", "app", "dmg"],
  },
  { id: "other", label: "Sonstige", color: "#6b7a8f", extensions: [] },
];

const BY_EXT = new Map<string, FileCategory>();
for (const c of CATEGORIES) for (const e of c.extensions) BY_EXT.set(e, c);
const FOLDER = CATEGORIES[0];
const OTHER = CATEGORIES[CATEGORIES.length - 1];

export function categoryOf(item: Pick<ItemView, "kind" | "extension">): FileCategory {
  if (item.kind === "folder") return FOLDER;
  return BY_EXT.get(item.extension.toLowerCase()) ?? OTHER;
}

/**
 * Splits already-sorted items into non-empty groups in category order.
 * The order inside each group is preserved.
 */
export function groupByCategory<T extends Pick<ItemView, "kind" | "extension">>(
  items: T[],
): { category: FileCategory; items: T[] }[] {
  const buckets = new Map<string, T[]>();
  for (const i of items) {
    const id = categoryOf(i).id;
    let b = buckets.get(id);
    if (!b) buckets.set(id, (b = []));
    b.push(i);
  }
  return CATEGORIES.filter((c) => buckets.has(c.id)).map((c) => ({ category: c, items: buckets.get(c.id)! }));
}
