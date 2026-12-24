import type { Meta, StoryObj } from "@storybook/react-vite"
import { userEvent, within } from "storybook/test"
import { Menu, MenuDivider, MenuItem } from "./menu.tsx"

const meta = {
	title: "UI/Menu",
	component: Menu,
	args: {
		label: "Menu usaha",
		trigger: "Kopi Senja",
		triggerLabel: "Menu usaha Kopi Senja",
		children: (
			<>
				<MenuItem icon="gear" label="Pengaturan" onSelect={() => undefined} />
				<MenuDivider />
				<MenuItem icon="logout" label="Keluar" isDisabled onSelect={() => undefined} />
			</>
		),
	},
} satisfies Meta<typeof Menu>

export default meta
type Story = StoryObj<typeof meta>

export const Closed: Story = {}
export const Open: Story = {
	play: async ({ canvasElement }) => {
		await userEvent.click(
			within(canvasElement).getByRole("button", { name: "Menu usaha Kopi Senja" }),
		)
	},
}
export const LongLabel: Story = {
	...Open,
	args: {
		children: (
			<MenuItem label={"Warung Nasi Ibu Kokom cabang ".repeat(4)} onSelect={() => undefined} />
		),
	},
}
