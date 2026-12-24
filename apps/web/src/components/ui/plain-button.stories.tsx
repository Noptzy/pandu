import type { Meta, StoryObj } from "@storybook/react-vite"
import { PlainButton } from "./plain-button.tsx"

const meta = {
	title: "UI/PlainButton",
	component: PlainButton,
	args: { children: "Coblong", className: "rounded-md px-3 py-2 hover:bg-surface-2" },
} satisfies Meta<typeof PlainButton>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Disabled: Story = { args: { isDisabled: true } }
