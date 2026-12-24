import type { AreaMode } from "@web/components/features/map/map-types.ts"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { ShapeOverlay } from "./shape-overlay.tsx"
import { EMPTY_FILL, shapeStyles } from "./shape-styles.ts"
import { useAreaShapes } from "./use-area-shapes.ts"

type AreaShapesProps = {
	label: string
	mode: AreaMode
	ranks: number
	focusId?: number | null
	className?: string
}

export function AreaShapes(props: AreaShapesProps): ReactElement {
	const view = useAreaShapes(props.mode, props.ranks)
	return (
		<svg
			viewBox={view.viewBox}
			role="img"
			aria-label={props.label}
			className={cn("block h-auto w-full", props.className)}
		>
			{view.shapes.map((shape) => (
				<path
					key={shape.id}
					d={shape.path}
					data-area={shape.id}
					className={cn(shape.ramp === null && EMPTY_FILL, shapeStyles({ ramp: shape.ramp }))}
				>
					<title>{shape.title}</title>
				</path>
			))}
			<ShapeOverlay view={view} focusId={props.focusId ?? null} />
		</svg>
	)
}
