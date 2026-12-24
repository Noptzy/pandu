import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import {
	Checkbox as AriaCheckbox,
	type CheckboxProps as AriaCheckboxProps,
} from "react-aria-components"
import { Icon } from "./icon.tsx"

export type CheckboxProps = Omit<AriaCheckboxProps, "className" | "children"> & {
	className?: string
	children: ReactNode
}

const ROW = [
	"group relative flex h-9 cursor-pointer items-center gap-2.5 rounded-sm px-2 text-[14px] outline-none pointer-coarse:h-11",
	"hover:bg-surface-2 data-[disabled]:cursor-default data-[disabled]:opacity-45",
]

const BOX = [
	"grid size-[18px] flex-none place-items-center rounded-[5px] border-[1.5px] border-border-strong bg-surface",
	"[transition:background-color_140ms_ease,border-color_140ms_ease]",
	"group-data-[selected]:border-accent group-data-[selected]:bg-accent",
	"group-data-[focus-visible]:outline-2 group-data-[focus-visible]:outline-offset-2 group-data-[focus-visible]:outline-accent",
]

export function Checkbox({ className, children, ...rest }: CheckboxProps): ReactElement {
	return (
		<AriaCheckbox {...rest} className={cn(ROW, className)}>
			<span aria-hidden="true" className={cn(BOX)}>
				<Icon
					name="check"
					size={12}
					className="scale-[.8] stroke-[3] text-accent-fg opacity-0 [transition:opacity_120ms_ease,scale_140ms_var(--ease-out)] group-data-[selected]:scale-100 group-data-[selected]:opacity-100"
				/>
			</span>
			{children}
		</AriaCheckbox>
	)
}
