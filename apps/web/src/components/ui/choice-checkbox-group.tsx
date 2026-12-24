import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { Checkbox, CheckboxGroup } from "react-aria-components"
import { type ChoiceItem, ChoiceLeaf, choiceItemStyles } from "./choice-group.tsx"

export type ChoiceCheckboxGroupProps = {
	name: string
	label: string
	labelledBy?: string
	describedBy?: string
	isInvalid?: boolean
	items: readonly ChoiceItem[]
	value: readonly string[]
	onChange: (value: string[]) => void
	className?: string
}

export function ChoiceCheckboxGroup(props: ChoiceCheckboxGroupProps): ReactElement {
	return (
		<CheckboxGroup
			name={props.name}
			aria-label={props.label}
			aria-labelledby={props.labelledBy}
			aria-describedby={props.describedBy}
			isInvalid={props.isInvalid}
			value={[...props.value]}
			onChange={props.onChange}
			className={cn("grid grid-cols-2 gap-2", props.className)}
		>
			{props.items.map((item) => (
				<Checkbox
					key={item.value}
					value={item.value}
					className={choiceItemStyles({ variant: "chip" })}
				>
					{item.label}
					<ChoiceLeaf />
				</Checkbox>
			))}
		</CheckboxGroup>
	)
}
