import { cn } from "@web/libs/clsx"
import { cva, type VariantProps } from "class-variance-authority"
import type { ReactElement } from "react"

const letterMark = cva(
	"inline-grid flex-none place-items-center rounded-leaf leading-none font-bold not-italic",
	{
		variants: {
			tone: { solid: "bg-accent text-accent-fg", soft: "bg-accent-soft text-accent" },
			size: { sm: "size-5 text-[11px]", md: "size-6 text-[12px]" },
		},
		defaultVariants: { tone: "solid", size: "md" },
	},
)

type LetterMarkProps = VariantProps<typeof letterMark> & {
	letter: string
	className?: string
}

export function LetterMark(props: LetterMarkProps): ReactElement {
	return (
		<span className={cn(letterMark({ tone: props.tone, size: props.size }), props.className)}>
			{props.letter}
		</span>
	)
}
