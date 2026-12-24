import type { Meta, StoryObj } from "@storybook/react-vite"
import { LetterMark } from "./letter-mark.tsx"

const meta = {
	title: "UI/LetterMark",
	component: LetterMark,
	args: { letter: "A" },
} satisfies Meta<typeof LetterMark>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Soft: Story = { args: { letter: "B", tone: "soft" } }
export const Small: Story = { args: { letter: "C", size: "sm" } }
