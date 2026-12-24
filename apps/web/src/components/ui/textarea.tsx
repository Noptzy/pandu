import { cn } from "@web/libs/clsx"
import type { ReactElement, RefObject } from "react"
import { Label, TextArea, TextField, type TextFieldProps } from "react-aria-components"
import { useAutoGrow } from "./use-auto-grow.ts"

export type TextareaProps = Omit<TextFieldProps, "children" | "className"> & {
	label: string
	placeholder?: string
	rows?: number
	className?: string
	textAreaRef?: RefObject<HTMLTextAreaElement | null>
	autoGrow?: boolean
}

export function Textarea({
	label,
	placeholder,
	rows = 1,
	className,
	textAreaRef,
	autoGrow = false,
	...rest
}: TextareaProps): ReactElement {
	const inputRef = useAutoGrow(textAreaRef, autoGrow, rest.value)
	return (
		<TextField {...rest} className="flex flex-1">
			<Label className="sr-only">{label}</Label>
			<TextArea
				ref={inputRef}
				rows={rows}
				placeholder={placeholder}
				className={cn(
					"w-full resize-none border-0 bg-transparent text-text outline-none placeholder:text-text-faint",
					className,
				)}
			/>
		</TextField>
	)
}
