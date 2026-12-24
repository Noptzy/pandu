import type { Meta, StoryObj } from "@storybook/react-vite"
import { Button } from "./button.tsx"
import { Dialog } from "./dialog.tsx"
import { Icon } from "./icon.tsx"

const meta = {
	title: "UI/Dialog",
	component: Dialog,
	parameters: { controlled: { value: "isOpen", handler: "onOpenChange" } },
	args: {
		isOpen: true,
		title: "Hapus menu Cappuccino?",
		closeIcon: <Icon name="x" />,
		children: "Menu dan 30 catatan penjualannya akan hilang dan tidak bisa dikembalikan.",
	},
} satisfies Meta<typeof Dialog>

export default meta
type Story = StoryObj<typeof meta>

export const Open: Story = {}
export const WithFooter: Story = {
	args: {
		description: "Tindakan ini tidak bisa dibatalkan",
		footer: (
			<>
				<Button>Batal</Button>
				<Button variant="danger">Ya, hapus menu</Button>
			</>
		),
	},
}
export const LongText: Story = {
	args: {
		title: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		description: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		children: "Isi yang sangat panjang. ".repeat(200),
	},
}
