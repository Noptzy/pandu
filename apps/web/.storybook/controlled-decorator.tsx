import type { Decorator } from "@storybook/react-vite"
import { useArgs } from "storybook/preview-api"

export const withControlledArg: Decorator = (Story, context) => {
	const [, updateArgs] = useArgs()
	const { controlled } = context.parameters
	if (!controlled) return <Story />
	const { value, handler } = controlled
	return (
		<Story
			args={{
				...context.args,
				[handler]: (next: unknown) => updateArgs({ [value]: next }),
			}}
		/>
	)
}
