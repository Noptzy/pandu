import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import type { LayerSwatch as LayerSwatchKind } from "./layer-items.ts"

type LayerSwatchProps = {
	kind: LayerSwatchKind
}

const KIND_STYLE: Record<LayerSwatchKind, string> = {
	kafe: "bg-cat-kafe ring-[1.5px] ring-cat-kafe-line",
	resto: "bg-cat-resto ring-[1.5px] ring-cat-resto-line",
	kudapan: "bg-cat-kudapan ring-[1.5px] ring-cat-kudapan-line",
	ring: "border-[1.5px] border-gen-ring",
}

export function LayerSwatch(props: LayerSwatchProps): ReactElement {
	return (
		<span
			aria-hidden="true"
			className={cn("size-2.5 flex-none rounded-full", KIND_STYLE[props.kind])}
		/>
	)
}
