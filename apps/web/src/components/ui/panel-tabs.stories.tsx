import type { Meta, StoryObj } from "@storybook/react-vite"
import { PanelTabs } from "./panel-tabs.tsx"

const meta = {
	title: "UI/PanelTabs",
	component: PanelTabs,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: {
		label: "Panel peta",
		value: "jelajah",
		onChange: () => undefined,
		tabs: [
			{ id: "jelajah", label: "Jelajah", content: <p className="px-3">Daftar kecamatan</p> },
			{ id: "tanya", label: "Tanya asisten", content: <p className="px-3">Percakapan</p> },
		],
	},
} satisfies Meta<typeof PanelTabs>

export default meta
type Story = StoryObj<typeof meta>

export const FirstTab: Story = {}
export const SecondTab: Story = { args: { value: "tanya" } }
export const WithTrailing: Story = { args: { trailing: <span>30 area</span> } }
export const LongText: Story = {
	args: {
		value: "panjang",
		tabs: [
			{
				id: "panjang",
				label: "Panjang",
				content: <p className="px-3">{"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}</p>,
			},
		],
	},
}
