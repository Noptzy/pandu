import type { Meta, StoryObj } from "@storybook/react-vite"
import { userEvent, within } from "storybook/test"
import { PasswordInput, SHOW_PASSWORD_LABEL } from "./password-input.tsx"

const meta = {
	title: "UI/PasswordInput",
	component: PasswordInput,
	args: { label: "Kata sandi", autoComplete: "new-password" },
} satisfies Meta<typeof PasswordInput>

export default meta
type Story = StoryObj<typeof meta>

export const Empty: Story = {}
export const Masked: Story = { args: { defaultValue: "kopi susu gula aren" } }
export const Revealed: Story = {
	args: { defaultValue: "kopi susu gula aren" },
	play: async ({ canvasElement }) => {
		await userEvent.click(within(canvasElement).getByRole("button", { name: SHOW_PASSWORD_LABEL }))
	},
}
export const Invalid: Story = {
	args: { defaultValue: "kopi", error: "Kata sandi minimal 12 karakter." },
}
export const Disabled: Story = { args: { isDisabled: true } }
export const WithLabelAction: Story = {
	args: { labelAction: <a href="#lupa">Lupa kata sandi?</a> },
}
