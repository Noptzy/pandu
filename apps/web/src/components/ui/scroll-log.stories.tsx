import type { Meta, StoryObj } from "@storybook/react-vite"
import { ScrollLog } from "./scroll-log.tsx"

const meta = {
	title: "UI/ScrollLog",
	component: ScrollLog,
	decorators: [
		(Story) => (
			<div className="relative flex h-80 flex-col">
				<Story />
			</div>
		),
	],
	args: {
		label: "Percakapan",
		jumpLabel: "Ke bagian paling bawah",
		startedKey: 0,
		openedKey: 0,
		isBusy: false,
		isResting: false,
		children: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(200),
	},
} satisfies Meta<typeof ScrollLog>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Resting: Story = { args: { isResting: true, children: "Belum ada percakapan" } }
