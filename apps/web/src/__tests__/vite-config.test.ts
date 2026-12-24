import { resolve } from "node:path"
import { type ConfigEnv, loadConfigFromFile, type PluginOption } from "vite"
import { describe, expect, it } from "vitest"

const WEB_ROOT = resolve(import.meta.dirname, "../..")

async function pluginNames(option: PluginOption): Promise<string[]> {
	const resolved = await option
	if (!resolved) return []
	if (Array.isArray(resolved)) return (await Promise.all(resolved.map(pluginNames))).flat()
	return [resolved.name]
}

async function namesFor(env: ConfigEnv): Promise<string[]> {
	const loaded = await loadConfigFromFile(env, undefined, WEB_ROOT, "silent")
	return pluginNames(loaded?.config.plugins ?? [])
}

const isDialKit = (name: string) => name.startsWith("dialkit")

describe("vite.config", () => {
	it.each<ConfigEnv>([
		{ command: "build", mode: "production" },
		{ command: "build", mode: "development" },
		{ command: "build", mode: "staging" },
		{ command: "serve", mode: "production", isPreview: true },
		{ command: "serve", mode: "production" },
		{ command: "serve", mode: "test" },
		{ command: "serve", mode: "staging" },
		{ command: "serve", mode: "" },
	])("tidak memasang plugin DialKit untuk $command mode '$mode'", async (env) => {
		const names = await namesFor(env)

		expect(names.length).toBeGreaterThan(0)
		expect(names.filter(isDialKit)).toEqual([])
	})

	it("memasang plugin DialKit hanya untuk server pengembangan", async () => {
		const names = await namesFor({ command: "serve", mode: "development" })

		expect(names).toContain("dialkit")
		expect(names.filter(isDialKit).length).toBeGreaterThan(0)
	})

	it("tetap memasang plugin lain di build produksi", async () => {
		const production = await namesFor({ command: "build", mode: "production" })
		const development = await namesFor({ command: "serve", mode: "development" })

		expect(production).toEqual(development.filter((name) => !isDialKit(name)))
	})
})
