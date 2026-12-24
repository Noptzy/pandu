import type { Meta, StoryObj } from "@storybook/react-vite"
import { LoadingLines } from "./loading-lines.tsx"

const meta = {
	title: "UI/LoadingLines",
	component: LoadingLines,
	args: { label: "Memuat daftar menu" },
} satisfies Meta<typeof LoadingLines>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
