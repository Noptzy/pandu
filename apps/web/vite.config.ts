import { fileURLToPath } from "node:url"
import tailwindcss from "@tailwindcss/vite"
import { tanstackRouter } from "@tanstack/router-plugin/vite"
import react from "@vitejs/plugin-react"
import { dialkit } from "dialkit/vite"
import { runnerImport } from "vite"
import { defineConfig } from "vitest/config"
import { petaShellPlugin } from "./src/prerender/peta-shell-plugin.ts"

const apiProxy = { "/api": process.env.E2E_API_ORIGIN ?? "http://127.0.0.1:8080" }
const alias = { "@web": fileURLToPath(new URL("./src", import.meta.url)) }

async function renderShell(): Promise<string> {
	const entry = fileURLToPath(new URL("./src/prerender/render-peta-shell.tsx", import.meta.url))
	const { module } = await runnerImport<typeof import("./src/prerender/render-peta-shell.tsx")>(
		entry,
		{ resolve: { alias } },
	)
	return module.renderPetaShell()
}

export default defineConfig(({ command, mode }) => ({
	plugins: [
		tanstackRouter({
			target: "react",
			autoCodeSplitting: true,
			routesDirectory: "src/routes",
			generatedRouteTree: "src/route-tree.gen.ts",
			routeFileIgnorePattern:
				"^(_apis|_hooks|_schema|_stores|_constants|_components|_data|__tests__)",
		}),
		react(),
		tailwindcss(),
		petaShellPlugin(renderShell),
		...(command === "serve" && mode === "development" ? [dialkit()] : []),
	],
	resolve: { alias },
	server: {
		port: 5180,
		strictPort: true,
		proxy: apiProxy,
	},
	preview: {
		proxy: apiProxy,
	},
	test: {
		environment: "jsdom",
		include: ["src/**/__tests__/**/*.test.{ts,tsx}"],
		setupFiles: ["./src/test-setup.ts"],
	},
}))
