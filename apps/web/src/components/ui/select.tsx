import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import {
	Select as AriaSelect,
	Button,
	FieldError,
	Label,
	ListBox,
	ListBoxItem,
	Popover,
	SelectValue,
} from "react-aria-components"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"
import { POPOVER_PANEL } from "./popover.tsx"

export type SelectItem = {
	id: string
	label: string
}

export type SelectProps = {
	label: string
	name: string
	items: readonly SelectItem[]
	value: string | null
	onChange: (id: string) => void
	placeholder: string
	error?: string
	isDisabled?: boolean
	className?: string
	hideLabel?: boolean
	icon?: IconName
	look?: "field" | "button"
}

const triggerStyles = cva(
	[
		"relative flex w-full min-w-0 cursor-pointer items-center justify-between gap-2 rounded-md border bg-surface text-left text-[14px] text-text outline-none",
		"[transition:border-color_160ms_ease,box-shadow_160ms_ease,background-color_160ms_ease]",
		"data-[disabled]:cursor-default data-[disabled]:opacity-45",
	],
	{
		variants: {
			look: {
				field:
					"h-[42px] px-3 hover:not-aria-expanded:border-text-faint aria-expanded:border-accent aria-expanded:shadow-[0_0_0_3px_var(--accent-soft)] pointer-coarse:h-11",
				button:
					"h-10 px-4 font-semibold hover:bg-surface-2 pointer-coarse:before:absolute pointer-coarse:before:inset-x-0 pointer-coarse:before:-inset-y-0.5",
			},
			invalid: { true: "border-danger", false: "border-border-strong" },
		},
	},
)

const OPTION = [
	"flex min-h-[38px] cursor-pointer items-center gap-2.5 rounded-sm px-2.5 text-[14px] outline-none pointer-coarse:min-h-11",
	"data-[focused]:bg-surface-2 data-[hovered]:bg-surface-2",
	"data-[selected]:font-semibold data-[selected]:text-accent data-[selected]:after:ml-auto data-[selected]:after:size-2 data-[selected]:after:rounded-leaf data-[selected]:after:bg-accent",
]

export function Select(props: SelectProps): ReactElement {
	const invalid = Boolean(props.error)
	return (
		<AriaSelect
			name={props.name}
			aria-label={props.label}
			selectedKey={props.value}
			onSelectionChange={(key) => props.onChange(String(key))}
			placeholder={props.placeholder}
			isDisabled={props.isDisabled}
			isInvalid={invalid}
			validationBehavior="aria"
			className={cn("grid content-start gap-[7px]", props.className)}
		>
			<Label className={cn("text-[14px] font-semibold", props.hideLabel && "sr-only")}>
				{props.label}
			</Label>
			<Button
				data-trigger-for={props.name}
				className={triggerStyles({ look: props.look ?? "field", invalid })}
			>
				{props.icon && <Icon name={props.icon} className="text-text-faint" />}
				<SelectValue className="flex-1 truncate data-[placeholder]:text-text-faint" />
				<Icon name="down" className="text-text-faint" />
			</Button>
			<FieldError className="text-[13px] text-danger">{props.error}</FieldError>
			<Popover offset={6} className={cn(POPOVER_PANEL, "min-w-[max(220px,var(--trigger-width))]")}>
				<ListBox items={props.items} className="max-h-[260px] overflow-auto outline-none">
					{(item) => (
						<ListBoxItem id={item.id} textValue={item.label} className={cn(OPTION)}>
							{item.label}
						</ListBoxItem>
					)}
				</ListBox>
			</Popover>
		</AriaSelect>
	)
}
