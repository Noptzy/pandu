import type { Meta, StoryObj } from "@storybook/react-vite"
import { SideDrawer } from "./side-drawer.tsx"

const meta = {
	title: "UI/SideDrawer",
	component: SideDrawer,
	args: {
		label: "Riwayat percakapan",
		isOpen: true,
		onOpenChange: () => undefined,
		children: "Daftar percakapan",
	},
} satisfies Meta<typeof SideDrawer>

export default meta
type Story = StoryObj<typeof meta>

export const Open: Story = {}
export const Closed: Story = { args: { isOpen: false } }
export const LongContent: Story = {
	args: { children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(80) },
}
