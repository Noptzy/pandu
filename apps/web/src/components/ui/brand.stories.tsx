import type { Meta, StoryObj } from "@storybook/react-vite"
import { Brand } from "./brand.tsx"

const meta = { title: "UI/Brand", component: Brand } satisfies Meta<typeof Brand>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Large: Story = { args: { width: 48 } }
