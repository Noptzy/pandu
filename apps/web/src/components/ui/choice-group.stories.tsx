import type { Meta, StoryObj } from "@storybook/react-vite"
import { ChoiceGroup, type ChoiceItem } from "./choice-group.tsx"

const items: readonly ChoiceItem[] = [
	{ value: "baru", label: "Baru mau buka", description: "Belum punya tempat" },
	{ value: "jalan", label: "Sudah jalan", description: "Punya satu tempat" },
	{ value: "cabang", label: "Buka cabang", description: "Mau menambah tempat" },
]

const meta = {
	title: "UI/ChoiceGroup",
	component: ChoiceGroup,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: {
		name: "tahap",
		label: "Tahap usahamu",
		variant: "card",
		items,
		value: null,
		onChange: () => undefined,
	},
} satisfies Meta<typeof ChoiceGroup>

export default meta
type Story = StoryObj<typeof meta>

export const CardVariant: Story = {
	args: { value: "baru" },
}
export const ChipVariant: Story = {
	args: { variant: "chip", items: items.map(({ value, label }) => ({ value, label })) },
}
export const TierVariant: Story = {
	args: { variant: "tier", value: "jalan" },
}
export const Invalid: Story = { args: { variant: "chip", isInvalid: true } }
export const Empty: Story = { args: { items: [] } }
export const LongText: Story = {
	args: {
		items: [
			{
				value: "panjang",
				label: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
				description: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5),
			},
		],
	},
}
