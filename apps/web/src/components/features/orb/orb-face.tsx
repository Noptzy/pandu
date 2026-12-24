import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import type { OrbFaceProps } from "./orb-types.ts"
import { useOrb } from "./use-orb.ts"

export function OrbFace(props: OrbFaceProps): ReactElement {
	const view = useOrb(props)

	return (
		<span
			{...view.rootProps}
			className={cn("relative block flex-none", props.className)}
			style={view.hostStyle}
		>
			<span ref={view.bodyRef} className="absolute" style={view.bodyStyle}>
				<span className="absolute inset-[7%] rounded-full" style={view.fallbackStyle} />
				{view.hasCanvas && (
					<canvas ref={view.canvasRef} className="absolute inset-0 block size-full" />
				)}
			</span>
			<svg
				ref={view.eyesRef}
				viewBox="0 0 100 100"
				aria-hidden="true"
				className="pointer-events-none absolute inset-0 block size-full overflow-visible"
			>
				{view.eyes.map((eye) => (
					<g key={eye.key} data-eye-gaze="">
						<g data-eye-lid="" style={{ transformOrigin: eye.origin }}>
							<rect
								x={eye.x}
								y={eye.y}
								width={eye.width}
								height={eye.height}
								rx={eye.rx}
								fill={view.eyeFill}
								transform={eye.transform}
							/>
						</g>
					</g>
				))}
			</svg>
		</span>
	)
}
