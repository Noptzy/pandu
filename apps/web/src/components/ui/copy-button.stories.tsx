import type { Meta, StoryObj } from "@storybook/react-vite"
import { CopyButton } from "./copy-button.tsx"

const meta = {
	title: "UI/CopyButton",
	component: CopyButton,
	args: { text: "Coblong paling cocok", label: "Salin jawaban" },
} satisfies Meta<typeof CopyButton>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
