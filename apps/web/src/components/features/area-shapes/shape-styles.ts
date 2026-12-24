import { cva } from "class-variance-authority"

export const shapeStyles = cva("stroke-background stroke-[2.5] [stroke-linejoin:round]", {
	variants: {
		ramp: {
			0: "fill-score-0",
			1: "fill-score-1",
			2: "fill-score-2",
			3: "fill-score-3",
			4: "fill-score-4",
		},
		isPickable: {
			true: "cursor-pointer outline-none [transition:opacity_160ms_ease] hover:opacity-[.82] focus-visible:stroke-accent focus-visible:stroke-[8]",
			false: "",
		},
	},
	defaultVariants: { isPickable: false },
})

export const EMPTY_FILL = "fill-surface-3"
