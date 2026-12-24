import type { Meta, StoryObj } from "@storybook/react-vite"
import { Sheet } from "./sheet.tsx"

const meta = {
	title: "UI/Sheet",
	component: Sheet,
	parameters: { controlled: { value: "isOpen", handler: "onOpenChange" } },
	args: {
		isOpen: true,
		title: "Cara menilai",
		children: "Skor dihitung dari enam faktor dengan bobot yang bisa dilihat.",
	},
} satisfies Meta<typeof Sheet>

export default meta
type Story = StoryObj<typeof meta>

export const Open: Story = {}
export const WithFooter: Story = { args: { footer: "Data: OpenStreetMap dan BPS" } }
export const LongText: Story = {
	args: {
		title: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		children: "Isi yang sangat panjang. ".repeat(300),
	},
}
