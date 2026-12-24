import { cn } from "@web/libs/clsx"
import { cva, type VariantProps } from "class-variance-authority"
import type { ReactElement, ReactNode } from "react"

const chip = cva(
	"inline-flex items-center gap-[5px] rounded-full border border-border bg-surface px-[10px] font-medium",
	{
		variants: {
			size: {
				md: "h-[26px] text-[12px] text-text",
				sm: "h-6 text-[11px] text-text-muted",
			},
		},
		defaultVariants: { size: "md" },
	},
)

type ChipProps = VariantProps<typeof chip> & {
	icon?: ReactNode
	className?: string
	children: ReactNode
}

export function Chip(props: ChipProps): ReactElement {
	return (
		<span className={cn(chip({ size: props.size }), props.className)}>
			{props.icon && (
				<span className="flex flex-none text-text-muted [&>svg]:size-[13px]">{props.icon}</span>
			)}
			{props.children}
		</span>
	)
}
