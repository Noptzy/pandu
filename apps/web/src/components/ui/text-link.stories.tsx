import type { Meta, StoryObj } from "@storybook/react-vite"
import {
	createMemoryHistory,
	createRootRoute,
	createRouter,
	RouterProvider,
} from "@tanstack/react-router"
import { TextLink } from "./text-link.tsx"

const meta = {
	title: "UI/TextLink",
	component: TextLink,
	args: { to: "/", children: "Lupa kata sandi?" },
	decorators: [
		(Story) => (
			<RouterProvider
				router={createRouter({
					routeTree: createRootRoute({ component: Story }),
					history: createMemoryHistory(),
				})}
			/>
		),
	],
} satisfies Meta<typeof TextLink>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
