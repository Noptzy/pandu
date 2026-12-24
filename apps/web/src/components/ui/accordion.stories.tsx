import type { Meta, StoryObj } from "@storybook/react-vite"
import { Accordion } from "./accordion.tsx"

const items = [
	{
		id: "data",
		question: "Dari mana data PANDU berasal?",
		answer: "Dari OpenStreetMap, Overture Maps, BPS, dan Open Data Kota Bandung.",
	},
	{ id: "biaya", question: "Apakah berbayar?", answer: "Tidak. PANDU gratis sepenuhnya." },
]

const meta = {
	title: "UI/Accordion",
	component: Accordion,
	args: { items, headingLevel: 3 },
} satisfies Meta<typeof Accordion>

export default meta
type Story = StoryObj<typeof meta>

export const Medium: Story = {}
export const Large: Story = { args: { size: "lg", openId: "data" } }
export const Empty: Story = { args: { items: [] } }
export const LongText: Story = {
	args: {
		items: [
			{
				id: "panjang",
				question: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
				answer: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
			},
		],
	},
}
