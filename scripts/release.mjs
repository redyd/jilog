#!/usr/bin/env node
/**
 * Bump version across package.json, src-tauri/tauri.conf.json, and src-tauri/Cargo.toml,
 * then commit, create an annotated tag vX.Y.Z, and push to origin.
 *
 * Usage:
 *   npm run release -- patch
 *   npm run release -- minor
 *   npm run release -- major
 *   npm run release -- 0.2.0
 */

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const arg = process.argv[2];
if (!arg) {
  console.error("Usage: npm run release -- <patch|minor|major|X.Y.Z>");
  process.exit(1);
}

const run = (cmd, args) => execFileSync(cmd, args, { stdio: "inherit" });
const capture = (cmd, args) => execFileSync(cmd, args, { encoding: "utf8" }).trim();

const status = capture("git", ["status", "--porcelain"]);
if (status) {
  console.error("Le répertoire de travail Git n'est pas propre. Commite ou stash tes changements d'abord.");
  process.exit(1);
}

const pkg = JSON.parse(readFileSync("package.json", "utf8"));
const [maj, min, pat] = pkg.version.split(".").map(Number);

let next;
if (arg === "patch") next = `${maj}.${min}.${pat + 1}`;
else if (arg === "minor") next = `${maj}.${min + 1}.0`;
else if (arg === "major") next = `${maj + 1}.0.0`;
else if (/^\d+\.\d+\.\d+$/.test(arg)) next = arg;
else {
  console.error(`Version invalide : "${arg}". Utilise patch, minor, major ou X.Y.Z.`);
  process.exit(1);
}

const tag = `v${next}`;
console.log(`Préparation de la release ${tag} (${pkg.version} → ${next})...`);

// 1. package.json
pkg.version = next;
writeFileSync("package.json", `${JSON.stringify(pkg, null, 2)}\n`);

// 2. src-tauri/tauri.conf.json
const tauriConf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
tauriConf.version = next;
writeFileSync("src-tauri/tauri.conf.json", `${JSON.stringify(tauriConf, null, 2)}\n`);

// 3. src-tauri/Cargo.toml
const cargoToml = readFileSync("src-tauri/Cargo.toml", "utf8");
const updatedCargo = cargoToml.replace(/^version = "[^"]+"$/m, `version = "${next}"`);
writeFileSync("src-tauri/Cargo.toml", updatedCargo);

// 4. Refresh Cargo.lock version entry
run("cargo", ["check", "--manifest-path", "src-tauri/Cargo.toml", "--offline"]);

// 5. Commit, tag & push
run("git", ["add", "package.json", "src-tauri/tauri.conf.json", "src-tauri/Cargo.toml", "src-tauri/Cargo.lock"]);
run("git", ["commit", "-m", `chore(release): ${tag}`]);
run("git", ["tag", "-a", tag, "-m", `Release ${tag}`]);
run("git", ["push", "origin", "HEAD", "--follow-tags"]);

console.log(`\nRelease ${tag} poussée ! GitHub Actions va construire et publier les binaires + latest.json.`);
