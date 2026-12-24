import { useMemo } from "react"
import { DEFAULT_BALANCE, eyeLayouts } from "./orb-expression.ts"
import { DEFAULT_ORB_SIZE, fallbackBackground, orbGeometry, orbRootProps } from "./orb-layout.ts"
import type { OrbFaceProps } from "./orb-types.ts"
import { useOrbCanvas } from "./use-orb-canvas.ts"
import { useOrbColors } from "./use-orb-colors.ts"
import { useOrbFace } from "./use-orb-face.ts"
import { useReducedMotion } from "./use-reduced-motion.ts"
import { useTabVisible } from "./use-tab-visible.ts"

export function useOrb(props: OrbFaceProps) {
	const { state = "idle", size = DEFAULT_ORB_SIZE, label, gaze = true } = props
	const balance = props.balance ?? DEFAULT_BALANCE
	const reducedMotion = useReducedMotion()
	const tabVisible = useTabVisible()
	const colors = useOrbColors(props.colors)
	const canvas = useOrbCanvas({ state, balance, colors, reducedMotion, tabVisible })
	const face = useOrbFace({ state, gaze, reducedMotion, tabVisible })
	const geometry = useMemo(() => orbGeometry(size), [size])
	const eyes = useMemo(() => eyeLayouts(state), [state])

	return {
		rootProps: orbRootProps(label),
		hostStyle: geometry.host,
		bodyStyle: geometry.body,
		fallbackStyle: { background: fallbackBackground(colors) },
		hasCanvas: !canvas.unsupported,
		canvasRef: canvas.canvasRef,
		bodyRef: face.bodyRef,
		eyesRef: face.eyesRef,
		eyeFill: colors.feature,
		eyes,
	}
}
