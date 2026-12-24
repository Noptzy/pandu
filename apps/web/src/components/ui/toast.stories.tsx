import type { Meta, StoryObj } from "@storybook/react-vite"
import { Icon } from "./icon.tsx"
import { ToastViewport } from "./toast.tsx"
import { clearToasts, pushToast } from "./toast-store.ts"

const meta = {
	title: "UI/ToastViewport",
	component: ToastViewport,
	args: {
		icons: {
			success: <Icon name="ok" size={18} />,
			info: <Icon name="info" size={18} />,
			danger: <Icon name="alert" size={18} />,
			close: <Icon name="x" size={15} />,
		},
	},
	beforeEach: () => {
		clearToasts()
		return clearToasts
	},
} satisfies Meta<typeof ToastViewport>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = {}
export const Persistent: Story = {
	play: () => {
		pushToast({ kind: "danger", title: "Tidak ada koneksi", text: "Perubahan belum tersimpan." })
	},
}
