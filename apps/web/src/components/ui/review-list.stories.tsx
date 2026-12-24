import type { Meta, StoryObj } from "@storybook/react-vite"
import { ReviewList } from "./review-list.tsx"

const meta = {
	title: "UI/ReviewList",
	component: ReviewList,
	args: {
		rows: [
			{ label: "Nama menu", value: "Es Kopi Pandan" },
			{ label: "Harga jual", value: "Rp20.000" },
		],
	},
} satisfies Meta<typeof ReviewList>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Accent: Story = { args: { tone: "accent" } }
export const LongText: Story = {
	args: { rows: [{ label: "Nama usaha", value: "kopi".repeat(60) }] },
}
