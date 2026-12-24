import type { Meta, StoryObj } from "@storybook/react-vite"
import { FieldDescription } from "./field-description.tsx"

const meta = {
	title: "UI/FieldDescription",
	component: FieldDescription,
	args: { children: "Minimal 12 karakter" },
} satisfies Meta<typeof FieldDescription>

export default meta
type Story = StoryObj<typeof meta>

export const Static: Story = {}
export const Live: Story = { args: { live: true, children: "Kekuatan kata sandi: cukup" } }
export const LongText: Story = {
	args: { children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
