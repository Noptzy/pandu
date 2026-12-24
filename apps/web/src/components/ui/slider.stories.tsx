import type { Meta, StoryObj } from "@storybook/react-vite"
import { Slider } from "./slider.tsx"

const meta = {
	title: "UI/Slider",
	component: Slider,
	parameters: { controlled: { value: "value", handler: "onChange" } },
	args: { label: "Laju jual", value: 40, onChange: () => undefined },
} satisfies Meta<typeof Slider>

export default meta
type Story = StoryObj<typeof meta>

export const Middle: Story = {}
export const Minimum: Story = { args: { value: 0 } }
export const Maximum: Story = { args: { value: 100 } }
export const WithHint: Story = { args: { hint: "Makin besar, makin diutamakan yang laku" } }
export const LongText: Story = {
	args: { label: "Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5) },
}
