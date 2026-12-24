import { useEffect, useRef, useState } from "react"
import { cssColorToOklab } from "./orb-color.ts"
import { shaderConfigFor } from "./orb-expression.ts"
import { createOrbLoop, type OrbLoop } from "./orb-loop.ts"
import { createOrbRenderer, type OrbRenderer } from "./orb-renderer.ts"
import { ORB_SHADER_DEFAULTS } from "./orb-shader.ts"
import type { OrbColors, OrbState } from "./orb-types.ts"

const VISIBILITY_MARGIN = "120px"

interface Rig {
	renderer: OrbRenderer
	loop: OrbLoop
}

export interface CanvasOptions {
	state: OrbState
	balance: number
	colors: OrbColors
	reducedMotion: boolean
	tabVisible: boolean
}

export function useOrbCanvas(options: CanvasOptions) {
	const { state, balance, colors, reducedMotion, tabVisible } = options
	const canvasRef = useRef<HTMLCanvasElement>(null)
	const [rig, setRig] = useState<Rig | null>(null)
	const [unsupported, setUnsupported] = useState(false)
	const [onScreen, setOnScreen] = useState(true)

	useEffect(() => {
		const canvas = canvasRef.current
		if (!canvas) return
		const renderer = createOrbRenderer(canvas)
		if (!renderer) {
			setUnsupported(true)
			return
		}
		renderer.resize()
		const loop = createOrbLoop((radians) => {
			renderer.setPhase(radians)
			renderer.draw()
		}, ORB_SHADER_DEFAULTS.duration)
		const resizeObserver =
			typeof ResizeObserver === "function"
				? new ResizeObserver(() => {
						if (renderer.resize()) renderer.draw()
					})
				: null
		const visibilityObserver =
			typeof IntersectionObserver === "function"
				? new IntersectionObserver(
						(entries) => {
							const latest = entries.at(-1)
							if (latest) setOnScreen(latest.isIntersecting)
						},
						{ rootMargin: VISIBILITY_MARGIN },
					)
				: null
		resizeObserver?.observe(canvas)
		visibilityObserver?.observe(canvas)
		setRig({ renderer, loop })
		return () => {
			loop.stop()
			resizeObserver?.disconnect()
			visibilityObserver?.disconnect()
			renderer.destroy()
		}
	}, [])

	useEffect(() => {
		if (!rig) return
		rig.renderer.configure(shaderConfigFor(state, balance), [
			cssColorToOklab(colors.body),
			cssColorToOklab(colors.edge),
		])
		rig.renderer.draw()
	}, [rig, state, balance, colors.body, colors.edge])

	useEffect(() => {
		if (!rig || reducedMotion || !tabVisible || !onScreen) return
		rig.loop.start()
		return () => rig.loop.stop()
	}, [rig, reducedMotion, tabVisible, onScreen])

	return { canvasRef, unsupported }
}
