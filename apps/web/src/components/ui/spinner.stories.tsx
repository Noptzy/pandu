import type { Meta, StoryObj } from "@storybook/react-vite"
import { Spinner } from "./spinner.tsx"

const meta = { title: "UI/Spinner", component: Spinner } satisfies Meta<typeof Spinner>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Accent: Story = { args: { className: "text-accent" } }
