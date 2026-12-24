import type { Meta, StoryObj } from "@storybook/react-vite"
import { Icon } from "./icon.tsx"
import { iconShapes } from "./icon-paths.ts"

const meta = {
	title: "UI/Icon",
	component: Icon,
	args: { name: "coffee" },
	argTypes: { name: { control: "select", options: Object.keys(iconShapes) } },
} satisfies Meta<typeof Icon>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Large: Story = { args: { size: 48 } }
export const Danger: Story = { args: { name: "alert", size: 24, className: "text-danger" } }
