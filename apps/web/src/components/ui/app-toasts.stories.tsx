import type { Meta, StoryObj } from "@storybook/react-vite"
import { AppToasts } from "./app-toasts.tsx"
import { clearToasts, pushToast } from "./toast-store.ts"

const meta = {
	title: "UI/AppToasts",
	component: AppToasts,
	beforeEach: () => {
		clearToasts()
		return clearToasts
	},
} satisfies Meta<typeof AppToasts>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = {}
export const Success: Story = {
	play: () => {
		pushToast({ kind: "success", title: "Menu tersimpan" })
	},
}
export const Info: Story = {
	play: () => {
		pushToast({ kind: "info", title: "Sesi kamu sudah habis", text: "Masuk lagi untuk lanjut." })
	},
}
export const Danger: Story = {
	play: () => {
		pushToast({ kind: "danger", title: "Belum berhasil keluar", text: "Coba lagi sebentar lagi." })
	},
}
export const Stacked: Story = {
	play: () => {
		pushToast({ kind: "danger", title: "Penjualan belum tersimpan" })
		pushToast({ kind: "danger", title: "Menu belum tersimpan" })
		pushToast({
			kind: "danger",
			title: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
			text: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		})
	},
}
