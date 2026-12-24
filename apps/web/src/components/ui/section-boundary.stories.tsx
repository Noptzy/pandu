import type { Meta, StoryObj } from "@storybook/react-vite"
import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import type { ReactElement } from "react"
import { SectionBoundary } from "./section-boundary.tsx"

const client = new QueryClient()
const waiting = new Promise<never>(() => undefined)

function Broken(): ReactElement {
	throw new Error("contoh")
}

function Slow(): ReactElement {
	throw waiting
}

const meta = {
	title: "UI/SectionBoundary",
	component: SectionBoundary,
	args: {
		name: "contoh",
		failedText: "Tabel belum bisa dimuat.",
		pending: "Memuat tabel",
		children: "Isi tabel",
	},
	decorators: [
		(Story) => (
			<QueryClientProvider client={client}>
				<Story />
			</QueryClientProvider>
		),
	],
} satisfies Meta<typeof SectionBoundary>

export default meta
type Story = StoryObj<typeof meta>

export const Ready: Story = {}
export const Pending: Story = { args: { children: <Slow /> } }
export const Failed: Story = { args: { children: <Broken /> } }
