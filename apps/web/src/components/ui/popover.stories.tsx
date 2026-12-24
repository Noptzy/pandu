import type { Meta, StoryObj } from "@storybook/react-vite"
import { userEvent, within } from "storybook/test"
import { Popover } from "./popover.tsx"

const meta = {
	title: "UI/Popover",
	component: Popover,
	args: {
		label: "Lapisan peta",
		trigger: "Lapisan",
		triggerIcon: "layers",
		children: "Titik F&B dan penarik keramaian",
	},
} satisfies Meta<typeof Popover>

export default meta
type Story = StoryObj<typeof meta>

export const Closed: Story = {}
export const Open: Story = {
	play: async ({ canvasElement }) => {
		await userEvent.click(within(canvasElement).getByRole("button", { name: "Lapisan" }))
	},
}
export const LongText: Story = {
	...Open,
	args: { children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
