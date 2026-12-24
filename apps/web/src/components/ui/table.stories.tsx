import type { Meta, StoryObj } from "@storybook/react-vite"
import {
	Table,
	TableBody,
	TableCell,
	TableColumnHeader,
	TableHead,
	TableRow,
	TableRowHeader,
} from "./table.tsx"

const head = (
	<TableHead>
		<TableRow>
			<TableColumnHeader>Faktor</TableColumnHeader>
			<TableColumnHeader highlighted>Coblong</TableColumnHeader>
			<TableColumnHeader>Sukajadi</TableColumnHeader>
		</TableRow>
	</TableHead>
)

const meta = {
	title: "UI/Table",
	component: Table,
} satisfies Meta<typeof Table>

export default meta
type Story = StoryObj<typeof meta>

export const Filled: Story = {
	args: {
		children: (
			<>
				{head}
				<TableBody>
					<TableRow>
						<TableRowHeader>Permintaan</TableRowHeader>
						<TableCell highlighted>83</TableCell>
						<TableCell>71</TableCell>
					</TableRow>
				</TableBody>
			</>
		),
	},
}
export const Empty: Story = {
	args: {
		children: (
			<>
				{head}
				<TableBody>
					<TableRow>
						<TableCell colSpan={3}>Belum ada area untuk dibandingkan</TableCell>
					</TableRow>
				</TableBody>
			</>
		),
	},
}
export const LongText: Story = {
	args: {
		children: (
			<>
				{head}
				<TableBody>
					<TableRow>
						<TableRowHeader>
							{"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}
						</TableRowHeader>
						<TableCell highlighted>
							{"Kopi susu gula aren kecamatan Bandung Kidul ".repeat(5)}
						</TableCell>
						<TableCell>71</TableCell>
					</TableRow>
				</TableBody>
			</>
		),
	},
}
