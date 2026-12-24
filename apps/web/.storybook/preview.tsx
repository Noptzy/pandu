import type { Preview } from "@storybook/react-vite"
import "@web/styles.css"
import { withControlledArg } from "./controlled-decorator.tsx"
import { DARK_THEME, LIGHT_THEME, withTheme } from "./theme-decorator.tsx"

const preview: Preview = {
	decorators: [withControlledArg, withTheme],
	globalTypes: {
		theme: {
			description: "Mode terang atau gelap",
			toolbar: {
				title: "Tema",
				icon: "circlehollow",
				items: [
					{ value: LIGHT_THEME, title: "Terang", icon: "sun" },
					{ value: DARK_THEME, title: "Gelap", icon: "moon" },
				],
				dynamicTitle: true,
			},
		},
	},
	initialGlobals: { theme: LIGHT_THEME },
	parameters: { layout: "padded" },
}

export default preview
