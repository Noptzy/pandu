import type { Meta, StoryObj } from "@storybook/react-vite"
import {
	createMemoryHistory,
	createRootRoute,
	createRouter,
	RouterProvider,
} from "@tanstack/react-router"
import { ButtonLink } from "./button-link.tsx"

const meta = {
	title: "UI/ButtonLink",
	component: ButtonLink,
	args: { to: "/", children: "Lihat hitungannya" },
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
} satisfies Meta<typeof ButtonLink>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = {}
export const Primary: Story = { args: { variant: "primary" } }
export const WithIcon: Story = { args: { icon: "upload" } }
export const SmallGhost: Story = { args: { variant: "ghost", size: "sm" } }
