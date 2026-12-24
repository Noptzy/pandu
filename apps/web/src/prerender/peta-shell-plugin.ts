import { readFile, writeFile } from "node:fs/promises"
import { resolve } from "node:path"
import type { Plugin } from "vite"
import { injectShell } from "./inject-shell.ts"

export const PETA_PAGE = "peta.html"

export function petaShellPlugin(render: () => Promise<string>): Plugin {
	let outDir = ""
	return {
		name: "pandu:peta-shell",
		apply: "build",
		configResolved(config) {
			outDir = resolve(config.root, config.build.outDir)
		},
		async closeBundle() {
			const html = await readFile(resolve(outDir, "index.html"), "utf8")
			await writeFile(resolve(outDir, PETA_PAGE), injectShell(html, await render()))
		},
	}
}
