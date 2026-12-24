import type { Meta, StoryObj } from "@storybook/react-vite"
import { FilePicker } from "./file-picker.tsx"

const meta = {
	title: "UI/FilePicker",
	component: FilePicker,
	args: {
		accept: [".csv", ".xlsx"],
		onPick: () => undefined,
		icon: "upload",
		children: "Pilih file penjualan",
	},
} satisfies Meta<typeof FilePicker>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Primary: Story = { args: { variant: "primary" } }
export const Disabled: Story = { args: { isDisabled: true } }
