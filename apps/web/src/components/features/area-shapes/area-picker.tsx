import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { ShapeOverlay } from "./shape-overlay.tsx"
import { EMPTY_FILL, shapeStyles } from "./shape-styles.ts"
import { type AreaPickerOptions, useAreaPicker } from "./use-area-picker.ts"

export function AreaPicker(props: AreaPickerOptions): ReactElement {
	const { view, groupProps, radioProps } = useAreaPicker(props)
	return (
		<svg {...groupProps} viewBox={view.viewBox} className="block h-auto w-full">
			<title>{props.label}</title>
			{view.shapes.map((shape) => (
				<path
					key={shape.id}
					{...radioProps(shape)}
					d={shape.path}
					data-area={shape.id}
					className={cn(
						shape.ramp === null && EMPTY_FILL,
						shapeStyles({ ramp: shape.ramp, isPickable: true }),
					)}
				>
					<title>{shape.title}</title>
				</path>
			))}
			<ShapeOverlay view={view} focusId={props.value} />
		</svg>
	)
}
