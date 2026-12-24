import type { Meta, StoryObj } from "@storybook/react-vite"
import { LineTabs } from "./line-tabs.tsx"

const meta = {
	title: "UI/LineTabs",
	component: LineTabs,
	args: {
		label: "Bagian produksi",
		value: "prioritas",
		onChange: () => undefined,
		items: [
			{ id: "prioritas", label: "Prioritas besok" },
			{ id: "menu", label: "Menu", count: 8 },
			{ id: "bobot", label: "Bobot" },
		],
		children: "Isi tab",
	},
} satisfies Meta<typeof LineTabs>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const WithCount: Story = { args: { value: "menu" } }
export const Narrow: Story = { args: { className: "w-56" } }
