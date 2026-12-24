import type { Meta, StoryObj } from "@storybook/react-vite"
import { Checkbox } from "./checkbox.tsx"

const meta = {
	title: "UI/Checkbox",
	component: Checkbox,
	args: { children: "Tampilkan titik F&B" },
} satisfies Meta<typeof Checkbox>

export default meta
type Story = StoryObj<typeof meta>

export const Unchecked: Story = {}
export const Checked: Story = { args: { defaultSelected: true } }
export const Disabled: Story = { args: { isDisabled: true } }
export const CheckedDisabled: Story = { args: { defaultSelected: true, isDisabled: true } }
export const LongText: Story = {
	args: { children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
