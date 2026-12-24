import type { Meta, StoryObj } from "@storybook/react-vite"
import { ListBox, ListBoxItem } from "./list-box.tsx"

const areas = ["Coblong", "Sukajadi", "Bandung Wetan"]

const meta = {
	title: "UI/ListBox",
	component: ListBox,
	parameters: { controlled: { value: "selectedKey", handler: "onSelect" } },
	args: {
		label: "Kecamatan",
		selectedKey: null,
		children: areas.map((area) => (
			<ListBoxItem key={area} id={area} textValue={area} className="px-3 py-2">
				{area}
			</ListBoxItem>
		)),
	},
} satisfies Meta<typeof ListBox>

export default meta
type Story = StoryObj<typeof meta>

export const Unselected: Story = {}
export const Selected: Story = { args: { selectedKey: "Sukajadi" } }
export const Highlighted: Story = {
	args: {
		children: (
			<ListBoxItem id="Coblong" textValue="Coblong" highlighted className="px-3 py-2">
				Coblong
			</ListBoxItem>
		),
	},
}
export const Empty: Story = { args: { children: [] } }
export const LongText: Story = {
	args: {
		children: (
			<ListBoxItem id="panjang" textValue="Panjang" className="px-3 py-2">
				{"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}
			</ListBoxItem>
		),
	},
}
