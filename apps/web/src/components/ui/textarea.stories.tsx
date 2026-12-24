import type { Meta, StoryObj } from "@storybook/react-vite"
import { Textarea } from "./textarea.tsx"

const meta = {
	title: "UI/Textarea",
	component: Textarea,
	args: { label: "Pertanyaan untuk asisten", placeholder: "Tanya soal lokasi usahamu" },
} satisfies Meta<typeof Textarea>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = {}
export const Filled: Story = { args: { defaultValue: "Di mana kedai kopi paling sedikit?" } }
export const Disabled: Story = { args: { isDisabled: true } }
export const LongText: Story = {
	args: { rows: 4, defaultValue: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
