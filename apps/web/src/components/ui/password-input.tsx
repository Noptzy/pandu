import { cn } from "@web/libs/clsx"
import { type ReactElement, type ReactNode, useEffect, useState } from "react"
import {
	Input as AriaInput,
	FieldError,
	Label,
	TextField,
	type TextFieldProps,
	ToggleButton,
} from "react-aria-components"
import { Icon } from "./icon.tsx"
import { iconButtonStyles } from "./icon-button.tsx"
import { inputStyles } from "./input.tsx"

export type PasswordInputProps = Omit<
	TextFieldProps,
	"children" | "className" | "isInvalid" | "type"
> & {
	label: string
	labelAction?: ReactNode
	error?: string
	placeholder?: string
	forceMask?: boolean
	className?: string
	children?: ReactNode
}

export const SHOW_PASSWORD_LABEL = "Tampilkan kata sandi"
export const HIDE_PASSWORD_LABEL = "Sembunyikan kata sandi"

export function PasswordInput({
	label,
	labelAction,
	error,
	placeholder,
	forceMask = false,
	className,
	children,
	...rest
}: PasswordInputProps): ReactElement {
	const [revealed, setRevealed] = useState(false)
	useEffect(() => {
		if (forceMask) setRevealed(false)
	}, [forceMask])
	const invalid = Boolean(error)
	return (
		<TextField
			{...rest}
			type={revealed ? "text" : "password"}
			isInvalid={invalid}
			className={cn("grid content-start gap-[7px]", className)}
		>
			<div className="flex items-baseline justify-between gap-3">
				<Label className="text-[14px] font-semibold">{label}</Label>
				{labelAction}
			</div>
			<div className="relative">
				<AriaInput
					placeholder={placeholder}
					className={cn(inputStyles({ invalid }), "pr-[46px]")}
				/>
				<ToggleButton
					isSelected={revealed}
					onChange={setRevealed}
					aria-label={revealed ? HIDE_PASSWORD_LABEL : SHOW_PASSWORD_LABEL}
					className={cn(
						iconButtonStyles(),
						"absolute top-[3px] right-[3px] outline-none data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:outline-accent pointer-coarse:top-1",
					)}
				>
					<Icon name={revealed ? "eye-off" : "eye"} />
				</ToggleButton>
			</div>
			{children}
			<FieldError className="text-[13px] text-danger">{error}</FieldError>
		</TextField>
	)
}
