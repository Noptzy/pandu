import type { StorybookConfig } from "@storybook/react-vite"

const config: StorybookConfig = {
	stories: ["../src/components/ui/**/*.stories.tsx"],
	addons: ["@storybook/addon-a11y"],
	staticDirs: ["../public"],
	core: { disableTelemetry: true },
	framework: {
		name: "@storybook/react-vite",
		options: { builder: { viteConfigPath: ".storybook/vite.config.ts" } },
	},
}

export default config
