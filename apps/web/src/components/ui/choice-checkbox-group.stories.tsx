import type { Meta, StoryObj } from "@storybook/react-vite"
import { ChoiceCheckboxGroup } from "./choice-checkbox-group.tsx"

const items = [
	{ value: "kopi", label: "Kopi" },
	{ value: "makanan", label: "Makanan berat" },
	{ value: "camilan", label: "Camilan" },
]

const meta = {
	title: "UI/ChoiceCheckboxGroup",
	component: ChoiceCheckboxGroup,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: { name: "produk", label: "Yang dijual", items, value: [], onChange: () => undefined },
} satisfies Meta<typeof ChoiceCheckboxGroup>

export default meta
type Story = StoryObj<typeof meta>

export const Unselected: Story = {}
export const Selected: Story = { args: { value: ["kopi", "camilan"] } }
export const Invalid: Story = { args: { isInvalid: true } }
export const Empty: Story = { args: { items: [] } }
export const LongText: Story = {
	args: {
		items: [{ value: "panjang", label: "Makanan berat dan lauk siap saji" }],
	},
}
