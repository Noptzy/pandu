import type { Meta, StoryObj } from "@storybook/react-vite"
import { NearView } from "./near-view.tsx"

const meta = {
	title: "UI/NearView",
	component: NearView,
	args: { children: "Tampil saat mendekati layar", className: "min-h-10" },
} satisfies Meta<typeof NearView>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
