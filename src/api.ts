import { invoke } from "@tauri-apps/api/core";

/** `link`: a web page; its `path` is the http(s) URL. */
export type Kind = "file" | "folder" | "link";

/** A link dropped from a browser; `title` if the browser provided the page title. */
export interface WebLink {
  url: string;
  title: string | null;
}

export interface SpaceSummary {
  id: string;
  name: string;
  color: string;
  createdAt: number;
  itemCount: number;
}

export interface ItemView {
  id: string;
  path: string;
  kind: Kind;
  name: string;
  label: string | null;
  note: string;
  tags: string[];
  addedAt: number;
  extension: string;
  location: string;
  network: boolean;
  parent: string;
}

export interface SpaceView {
  id: string;
  name: string;
  description: string;
  color: string;
  createdAt: number;
  items: ItemView[];
}

export interface AddResult {
  added: number;
  duplicates: number;
  missing: string[];
  offline: string[];
}

export type Status = "ok" | "missing" | "offline";

export interface Probe {
  path: string;
  status: Status;
  isDir: boolean;
  size: number | null;
  modified: number | null;
}

export interface SpaceHealth {
  spaceId: string;
  missing: number;
  offline: number;
}

export interface SearchHit {
  spaceId: string;
  spaceName: string;
  spaceColor: string;
  item: ItemView;
}

export interface TagCount {
  name: string;
  count: number;
}

export interface CopyResult {
  copied: number;
  missing: number;
  offline: number;
}

export interface StorageInfo {
  path: string;
  defaultPath: string;
  isDefault: boolean;
  warning: string | null;
}

export interface LocationCheck {
  path: string;
  exists: boolean;
  spaces: number | null;
  error: string | null;
}

export const api = {
  listSpaces: () => invoke<SpaceSummary[]>("list_spaces"),
  getSpace: (id: string) => invoke<SpaceView>("get_space", { id }),
  createSpace: (name: string) => invoke<SpaceSummary>("create_space", { name }),
  updateSpace: (id: string, patch: { name?: string; description?: string; color?: string }) =>
    invoke<void>("update_space", { id, ...patch }),
  deleteSpace: (id: string) => invoke<void>("delete_space", { id }),
  addPaths: (spaceId: string, paths: string[]) => invoke<AddResult>("add_paths", { spaceId, paths }),
  addLinks: (spaceId: string, links: WebLink[]) => invoke<AddResult>("add_links", { spaceId, links }),
  removeItem: (spaceId: string, itemId: string) => invoke<void>("remove_item", { spaceId, itemId }),
  updateItem: (spaceId: string, itemId: string, patch: { label?: string; note?: string; tags?: string[] }) =>
    invoke<void>("update_item", { spaceId, itemId, ...patch }),
  relinkItem: (spaceId: string, itemId: string, newPath: string) =>
    invoke<void>("relink_item", { spaceId, itemId, newPath }),
  search: (query: string) => invoke<SearchHit[]>("search", { query }),
  listTags: () => invoke<TagCount[]>("list_tags"),
  /** Empty tag: all items of all spaces. */
  itemsByTag: (tag: string) => invoke<SearchHit[]>("items_by_tag", { tag }),
  probe: (paths: string[]) => invoke<Probe[]>("probe", { paths }),
  spaceHealth: () => invoke<SpaceHealth[]>("space_health"),
  openPath: (path: string) => invoke<void>("open_path", { path }),
  /** Opens an http(s) link in the default browser. */
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  revealPath: (path: string) => invoke<void>("reveal_path", { path }),
  /** Opens the (nearest existing) folder of a missing item; reconnects network drives. */
  openLocation: (path: string) => invoke<void>("open_location", { path }),
  copyFiles: (paths: string[]) => invoke<CopyResult>("copy_files", { paths }),
  copyPaths: (paths: string[]) => invoke<void>("copy_paths", { paths }),
  storageInfo: () => invoke<StorageInfo>("storage_info"),
  /** `dir: null` = default location. */
  inspectLocation: (dir: string | null) => invoke<LocationCheck>("inspect_location", { dir }),
  changeLocation: (dir: string | null, useExisting: boolean) =>
    invoke<StorageInfo>("change_location", { dir, useExisting }),
};
