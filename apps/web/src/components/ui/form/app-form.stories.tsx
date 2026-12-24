import type { Meta, StoryObj } from "@storybook/react-vite"
import { userEvent, within } from "storybook/test"
import { FormHarness } from "./__tests__/form-harness.tsx"

const meta = {
	title: "UI/Form/AppForm",
	component: FormHarness,
	args: { onSubmit: async () => undefined },
} satisfies Meta<typeof FormHarness>

export default meta
type Story = StoryObj<typeof meta>

async function submitValid(canvasElement: HTMLElement): Promise<void> {
	const canvas = within(canvasElement)
	await userEvent.type(canvas.getByLabelText("Email"), "budi@contoh.id")
	await userEvent.type(canvas.getByLabelText("Kata sandi"), "kopi susu gula aren")
	await userEvent.click(canvas.getByRole("button", { name: "Kirim" }))
}

export const Empty: Story = {}
export const Invalid: Story = {
	play: async ({ canvasElement }) => {
		await userEvent.click(within(canvasElement).getByRole("button", { name: "Kirim" }))
	},
}
export const Submitting: Story = {
	args: { onSubmit: () => new Promise<undefined>(() => undefined) },
	play: ({ canvasElement }) => submitValid(canvasElement),
}
export const ServerError: Story = {
	args: {
		serverFeedback: {
			fields: { email: "Email ini sudah terdaftar." },
			message: "Akun belum bisa dibuat.",
		},
	},
	play: ({ canvasElement }) => submitValid(canvasElement),
}
export const SubmitDisabled: Story = { args: { holdSubmit: true } }
export const DangerSubmit: Story = { args: { submitVariant: "danger" } }
