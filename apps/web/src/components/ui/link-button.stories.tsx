import type { Meta, StoryObj } from "@storybook/react-vite"
import { LinkButton } from "./link-button.tsx"

const meta = {
	title: "UI/LinkButton",
	component: LinkButton,
	args: { children: "Jawab lagi" },
} satisfies Meta<typeof LinkButton>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Disabled: Story = { args: { isDisabled: true } }
