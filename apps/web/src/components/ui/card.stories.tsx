import type { Meta, StoryObj } from "@storybook/react-vite"
import { Button } from "./button.tsx"
import { Card, CardBody, CardHeader } from "./card.tsx"

const meta = {
	title: "UI/Card",
	component: Card,
} satisfies Meta<typeof Card>

export default meta
type Story = StoryObj<typeof meta>

export const BodyOnly: Story = {
	args: { children: <CardBody>Coblong cocok untuk kedai kopi.</CardBody> },
}
export const WithHeader: Story = {
	args: {
		children: (
			<>
				<CardHeader
					title="Prioritas besok"
					description="Dihitung dari penjualan 30 hari"
					actions={<Button size="sm">Ubah bobot</Button>}
				/>
				<CardBody>Buat 40 gelas cappuccino.</CardBody>
			</>
		),
	},
}
export const Empty: Story = {}
export const LongText: Story = {
	args: {
		children: (
			<>
				<CardHeader
					title={"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}
					description={"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}
				/>
				<CardBody>{"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}</CardBody>
			</>
		),
	},
}
