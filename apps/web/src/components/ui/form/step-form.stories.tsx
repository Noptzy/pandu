import type { Meta, StoryObj } from "@storybook/react-vite"
import { Button } from "../button.tsx"
import { Input } from "../input.tsx"
import { StepForm } from "./step-form.tsx"

const meta = {
	title: "UI/Form/StepForm",
	component: StepForm,
	args: {
		onSubmit: () => undefined,
		className: "grid gap-4",
		children: (
			<>
				<Input label="Nama usaha" />
				<Button type="submit" variant="primary">
					Lanjut
				</Button>
			</>
		),
	},
} satisfies Meta<typeof StepForm>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
