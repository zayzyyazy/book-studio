import { cpSync, existsSync, mkdirSync, rmSync } from "node:fs";
import { execSync } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const myAppsDir = join(process.env.HOME, "Desktop/My Apps");
const desktopApp = join(myAppsDir, "Book Studio.app");

const candidates = [
  join(root, "src-tauri/target/release/bundle/macos/Book Studio.app"),
  join(root, "src-tauri/src-tauri/target/release/bundle/macos/Book Studio.app"),
];

const source = candidates.find((p) => existsSync(p));
if (!source) {
  console.error("Built app not found. Run: npm run tauri:build:desktop");
  process.exit(1);
}

mkdirSync(myAppsDir, { recursive: true });
if (existsSync(desktopApp)) {
  rmSync(desktopApp, { recursive: true, force: true });
}
cpSync(source, desktopApp, { recursive: true });
try {
  execSync(`xattr -cr "${desktopApp}"`, { stdio: "inherit" });
} catch {
  /* optional */
}
console.log(`Installed: ${desktopApp}`);
