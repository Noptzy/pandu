import type { Meta, StoryObj } from "@storybook/react-vite"
import { IconButton } from "./icon-button.tsx"

const meta = {
	title: "UI/IconButton",
	component: IconButton,
	args: { icon: "gear", "aria-label": "Pengaturan" },
} satisfies Meta<typeof IconButton>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Bordered: Story = { args: { bordered: true } }
export const WithTip: Story = { args: { icon: "copy", "aria-label": "Salin", tip: "Salin" } }
export const Disabled: Story = { args: { bordered: true, isDisabled: true } }
