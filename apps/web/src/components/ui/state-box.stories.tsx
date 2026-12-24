import type { Meta, StoryObj } from "@storybook/react-vite"
import { Button } from "./button.tsx"
import { StateBox } from "./state-box.tsx"

const meta = {
	title: "UI/StateBox",
	component: StateBox,
	args: { title: "Belum ada menu", text: "Tambahkan menu pertamamu." },
} satisfies Meta<typeof StateBox>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = { args: { children: <Button variant="primary">Tambah menu</Button> } }
export const Failed: Story = {
	args: {
		role: "alert",
		title: "Daftar menu belum bisa dimuat",
		text: "Koneksi ke server terputus.",
		helpCode: "MNU-503",
		onRetry: () => undefined,
	},
}
export const Retrying: Story = { args: { ...Failed.args, isRetrying: true } }
export const LongText: Story = { args: { text: "kecamatan".repeat(40) } }
