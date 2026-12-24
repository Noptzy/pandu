import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import {
	Input as AriaInput,
	FieldError,
	Label,
	Text,
	TextField,
	type TextFieldProps,
} from "react-aria-components"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"

export const inputStyles = cva(
	[
		"h-[42px] w-full rounded-md border bg-surface px-3 text-text outline-none placeholder:text-text-faint pointer-coarse:h-11 [&::-webkit-search-cancel-button]:hidden",
		"disabled:cursor-default disabled:opacity-45",
		"[transition:border-color_160ms_ease,box-shadow_160ms_ease]",
	],
	{
		variants: {
			invalid: {
				true: "border-danger data-[focused]:shadow-[0_0_0_3px_var(--danger-soft)]",
				false:
					"border-border-strong hover:not-data-[focused]:border-text-faint data-[focused]:border-accent data-[focused]:shadow-[0_0_0_3px_var(--accent-soft)]",
			},
			withIcon: { true: "pl-9", false: "" },
		},
		defaultVariants: { invalid: false, withIcon: false },
	},
)

export type InputProps = Omit<TextFieldProps, "children" | "className" | "isInvalid"> & {
	label: string
	hideLabel?: boolean
	hint?: string
	error?: string
	icon?: IconName
	placeholder?: string
	className?: string
}

export function Input({
	label,
	hideLabel = false,
	hint,
	error,
	icon,
	placeholder,
	className,
	...rest
}: InputProps): ReactElement {
	const invalid = Boolean(error)
	return (
		<TextField
			{...rest}
			isInvalid={invalid}
			className={cn("grid content-start gap-[7px]", className)}
		>
			<Label className={cn("text-[14px] font-semibold", hideLabel && "sr-only")}>{label}</Label>
			<div className="relative flex-1">
				{icon && (
					<Icon
						name={icon}
						className="pointer-events-none absolute top-[13px] left-3 text-text-faint pointer-coarse:top-3.5"
					/>
				)}
				<AriaInput
					placeholder={placeholder}
					className={inputStyles({ invalid, withIcon: Boolean(icon) })}
				/>
			</div>
			{hint && !invalid && (
				<Text slot="description" className="text-[13px] text-text-faint">
					{hint}
				</Text>
			)}
			<FieldError className="text-[13px] text-danger">{error}</FieldError>
		</TextField>
	)
}
