import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { PETA_PAGE, petaShellPlugin } from "../peta-shell-plugin.ts"

let folder = ""

beforeEach(async () => {
	folder = await mkdtemp(join(tmpdir(), "pandu-shell-"))
})

afterEach(async () => {
	await rm(folder, { recursive: true, force: true })
})

type Hooks = {
	configResolved: (config: { root: string; build: { outDir: string } }) => void
	closeBundle: () => Promise<void>
}

function build(render: () => Promise<string>) {
	const plugin = petaShellPlugin(render)
	const hooks = plugin as unknown as Hooks
	hooks.configResolved({ root: folder, build: { outDir: "." } })
	return { plugin, run: () => hooks.closeBundle() }
}

describe("petaShellPlugin", () => {
	it("menulis peta.html dari index.html hasil build tanpa mengubah aslinya", async () => {
		await writeFile(join(folder, "index.html"), '<div id="root"></div>')
		const { plugin, run } = build(async () => "<p>kerangka</p>")

		await run()

		expect(plugin.apply).toBe("build")
		expect(await readFile(join(folder, PETA_PAGE), "utf8")).toBe(
			'<div id="root"><p>kerangka</p></div>',
		)
		expect(await readFile(join(folder, "index.html"), "utf8")).toBe('<div id="root"></div>')
	})

	it("menggagalkan build bila render gagal", async () => {
		await writeFile(join(folder, "index.html"), '<div id="root"></div>')
		const { run } = build(() => Promise.reject(new Error("render rusak")))

		await expect(run()).rejects.toThrow("render rusak")
	})
})
