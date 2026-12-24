import type { Meta, StoryObj } from "@storybook/react-vite"
import { Input } from "./input.tsx"

const meta = {
	title: "UI/Input",
	component: Input,
	args: { label: "Nama menu" },
} satisfies Meta<typeof Input>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = { args: { placeholder: "Cappuccino" } }
export const Filled: Story = { args: { defaultValue: "Cappuccino" } }
export const WithIcon: Story = {
	args: { label: "Cari kecamatan", hideLabel: true, icon: "search", placeholder: "Cari kecamatan" },
}
export const WithHint: Story = { args: { hint: "Dipakai di daftar menu" } }
export const Invalid: Story = { args: { error: "Tulis nama menunya dulu." } }
export const Disabled: Story = { args: { defaultValue: "Cappuccino", isDisabled: true } }
export const LongText: Story = {
	args: {
		label: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		defaultValue: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
		error: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
	},
}
