import type { ReactElement } from "react"
import type { ShapesView } from "./shape-view.ts"

type ShapeOverlayProps = {
	view: ShapesView
	focusId: number | null
}

export function ShapeOverlay(props: ShapeOverlayProps): ReactElement {
	const focus = props.view.shapes.find((shape) => shape.id === props.focusId)
	return (
		<g className="pointer-events-none">
			{focus && (
				<path
					d={focus.path}
					data-focus-area={focus.id}
					className="fill-none stroke-text stroke-[5] [stroke-linejoin:round]"
				/>
			)}
			{props.view.marks.map((mark) => (
				<g key={mark.id} transform={mark.transform}>
					<circle r="30" className="fill-surface stroke-accent stroke-[5]" />
					<text
						textAnchor="middle"
						dominantBaseline="central"
						className="fill-accent text-[30px] font-bold"
					>
						{mark.rank}
					</text>
				</g>
			))}
		</g>
	)
}
