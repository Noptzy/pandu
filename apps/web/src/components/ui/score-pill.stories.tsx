import type { Meta, StoryObj } from "@storybook/react-vite"
import { ScorePill } from "./score-pill.tsx"

const meta = {
	title: "UI/ScorePill",
	component: ScorePill,
	args: { ramp: 4, children: 83 },
} satisfies Meta<typeof ScorePill>

export default meta
type Story = StoryObj<typeof meta>

export const Highest: Story = {}
export const High: Story = { args: { ramp: 3, children: 67 } }
export const Middle: Story = { args: { ramp: 2, children: 52 } }
export const Low: Story = { args: { ramp: 1, children: 38 } }
export const Lowest: Story = { args: { ramp: 0, children: 21 } }
