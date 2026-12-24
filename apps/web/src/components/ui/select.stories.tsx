import type { Meta, StoryObj } from "@storybook/react-vite"
import { userEvent, within } from "storybook/test"
import { Select } from "./select.tsx"

const meta = {
	title: "UI/Select",
	component: Select,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: {
		label: "Kecamatan",
		name: "kecamatan",
		placeholder: "Pilih kecamatan",
		value: null,
		onChange: () => undefined,
		items: [
			{ id: "coblong", label: "Coblong" },
			{ id: "sukajadi", label: "Sukajadi" },
		],
	},
} satisfies Meta<typeof Select>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = {}
export const Selected: Story = { args: { value: "coblong", icon: "map" } }
export const Open: Story = {
	play: async ({ canvasElement }) => {
		await userEvent.click(within(canvasElement).getByRole("button"))
	},
}
export const Invalid: Story = { args: { error: "Pilih kecamatannya dulu." } }
export const Disabled: Story = { args: { isDisabled: true } }
export const LongText: Story = {
	args: {
		value: "panjang",
		items: [{ id: "panjang", label: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) }],
	},
}
