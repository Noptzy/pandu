import type { Meta, StoryObj } from "@storybook/react-vite"
import { Chip } from "./chip.tsx"
import { Icon } from "./icon.tsx"

const meta = {
	title: "UI/Chip",
	component: Chip,
	args: { children: "Kedai kopi" },
} satisfies Meta<typeof Chip>

export default meta
type Story = StoryObj<typeof meta>

export const Medium: Story = {}
export const Small: Story = { args: { size: "sm" } }
export const WithIcon: Story = { args: { icon: <Icon name="coffee" /> } }
export const LongText: Story = {
	args: { children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
