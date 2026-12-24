import type { Decorator } from "@storybook/react-vite"

export const DARK_THEME = "gelap"
export const LIGHT_THEME = "terang"

export const withTheme: Decorator = (Story, context) => {
	const dark = context.globals.theme === DARK_THEME
	const root = document.documentElement
	root.classList.toggle("dark", dark)
	root.setAttribute("data-theme", dark ? "dark" : "light")
	return <Story />
}
