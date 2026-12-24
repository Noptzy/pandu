import type { AreaMode } from "@web/components/features/map/map-types.ts"
import type { KeyboardEvent } from "react"
import { neighborShape } from "./shape-keys.ts"
import type { ShapeView } from "./shape-view.ts"
import { useAreaShapes } from "./use-area-shapes.ts"

export type AreaPickerOptions = {
	label: string
	mode: AreaMode
	ranks: number
	value: number | null
	onPick: (areaId: number) => void
}

function focusShape(from: SVGPathElement, areaId: number): void {
	from.ownerSVGElement?.querySelector<SVGPathElement>(`[data-area="${areaId}"]`)?.focus()
}

export function useAreaPicker(options: AreaPickerOptions) {
	const view = useAreaShapes(options.mode, options.ranks)
	const ids = view.shapes.map((shape) => shape.id)
	const tabStop = options.value ?? ids[0] ?? null

	const move = (event: KeyboardEvent<SVGPathElement>, areaId: number) => {
		const next = neighborShape(ids, areaId, event.key)
		if (next === undefined) return
		event.preventDefault()
		options.onPick(next)
		focusShape(event.currentTarget, next)
	}

	return {
		view,
		groupProps: { role: "radiogroup", "aria-label": options.label },
		radioProps: (shape: ShapeView) => ({
			role: "radio",
			"aria-label": shape.title,
			"aria-checked": shape.id === options.value,
			tabIndex: shape.id === tabStop ? 0 : -1,
			onClick: () => options.onPick(shape.id),
			onKeyDown: (event: KeyboardEvent<SVGPathElement>) => move(event, shape.id),
		}),
	}
}
