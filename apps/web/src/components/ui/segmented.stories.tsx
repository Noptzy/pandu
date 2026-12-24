import type { Meta, StoryObj } from "@storybook/react-vite"
import { Segmented } from "./segmented.tsx"

const meta = {
	title: "UI/Segmented",
	component: Segmented,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: {
		label: "Jenis usaha",
		value: "kopi",
		onChange: () => undefined,
		items: [
			{ id: "kopi", label: "Kedai kopi" },
			{ id: "makan", label: "Warung makan" },
		],
	},
} satisfies Meta<typeof Segmented>

export default meta
type Story = StoryObj<typeof meta>

export const RadioMode: Story = {}
export const TabMode: Story = { args: { mode: "tab" } }
export const Full: Story = { args: { full: true } }
