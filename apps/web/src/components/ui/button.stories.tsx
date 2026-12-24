import type { Meta, StoryObj } from "@storybook/react-vite"
import { Button } from "./button.tsx"

const meta = {
	title: "UI/Button",
	component: Button,
	args: { children: "Simpan perubahan" },
} satisfies Meta<typeof Button>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Primary: Story = { args: { variant: "primary" } }
export const Danger: Story = { args: { variant: "danger", children: "Ya, hapus menu" } }
export const Ghost: Story = { args: { variant: "ghost" } }
export const Small: Story = { args: { size: "sm" } }
export const Large: Story = { args: { size: "lg", variant: "primary" } }
export const WithIcons: Story = { args: { icon: "download", trailingIcon: "arrow" } }
export const Disabled: Story = { args: { variant: "primary", isDisabled: true } }
export const Pending: Story = { args: { variant: "primary", isPending: true } }
export const LongText: Story = { args: { children: "Hapus semua penjualan ganda bulan ini" } }
