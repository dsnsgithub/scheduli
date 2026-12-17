import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const webRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(webRoot, "..", "..");
const sharedAssets = path.join(repoRoot, "assets");
const distDir = path.join(webRoot, "dist");

function copyDir(src, dest) {
  if (!fs.existsSync(src)) return;
  fs.mkdirSync(dest, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const srcPath = path.join(src, entry.name);
    const destPath = path.join(dest, entry.name);
    if (entry.isDirectory()) {
      copyDir(srcPath, destPath);
    } else {
      fs.copyFileSync(srcPath, destPath);
    }
  }
}

fs.rmSync(distDir, { recursive: true, force: true });
fs.mkdirSync(distDir, { recursive: true });

// Copy static web app shell (index.html, styles.css, app.js)
copyDir(path.join(webRoot, "web"), distDir);

// Copy ALL shared public assets (dynamic/ day icons, mobile/ mockups & badges, favicon.ico, scheduli.png)
copyDir(path.join(sharedAssets, "public"), distDir);

// Copy shared Poppins fonts and DVHS bell schedule presets
copyDir(path.join(sharedAssets, "fonts"), path.join(distDir, "fonts"));
copyDir(path.join(sharedAssets, "database", "dvhs"), path.join(distDir, "database", "dvhs"));

console.log(`Built Scheduli web bundle into ${distDir} from shared assets at ${sharedAssets}`);
