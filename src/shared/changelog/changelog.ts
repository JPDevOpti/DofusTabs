// Lectura del registro de cambios: convierte el texto de CHANGELOG.md en versiones.

export interface ReleaseSection {
  title: string;
  items: string[];
}

export interface Release {
  version: string;
  date: string;
  summary: string;
  sections: ReleaseSection[];
}

const RELEASE = /^## (\S+)(?: - (.+))?$/;
const SECTION = /^### (.+)$/;
const ITEM = /^- (.+)$/;

export function parseChangelog(markdown: string): Release[] {
  const releases: Release[] = [];

  for (const raw of markdown.split(/\r?\n/)) {
    const line = raw.trim();

    const release = RELEASE.exec(line);
    if (release) {
      releases.push({ version: release[1], date: release[2] ?? "", summary: "", sections: [] });
      continue;
    }

    const current = releases[releases.length - 1];
    if (!current || line === "") continue;

    const section = SECTION.exec(line);
    if (section) {
      current.sections.push({ title: section[1], items: [] });
      continue;
    }

    const open = current.sections[current.sections.length - 1];
    const item = ITEM.exec(line);
    if (open && item) {
      open.items.push(item[1]);
    } else if (!open) {
      current.summary = current.summary ? `${current.summary} ${line}` : line;
    }
  }

  return releases;
}
