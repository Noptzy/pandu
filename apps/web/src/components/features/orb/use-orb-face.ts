import { useEffect, useRef } from "react"
import {
	easeGaze,
	followsPointer,
	GAZE_CENTER,
	pointerGaze,
	recentersOn,
	saccadeDelay,
	saccadeTarget,
} from "./orb-gaze.ts"
import {
	applyGaze,
	isDoubleBlink,
	nextBlinkDelay,
	playBlink,
	playLanding,
	playShake,
} from "./orb-motion.ts"
import type { GazePoint, OrbState } from "./orb-types.ts"

export interface FaceOptions {
	state: OrbState
	gaze: boolean
	reducedMotion: boolean
	tabVisible: boolean
}

export function useOrbFace(options: FaceOptions) {
	const { state, gaze, reducedMotion, tabVisible } = options
	const bodyRef = useRef<HTMLSpanElement>(null)
	const eyesRef = useRef<SVGSVGElement>(null)
	const target = useRef<GazePoint>(GAZE_CENTER)
	const current = useRef<GazePoint>(GAZE_CENTER)
	const running = !reducedMotion && tabVisible
	const trackPointer = !reducedMotion && followsPointer(state, gaze)
	const thinking = state === "thinking"
	const blinking = running && state !== "error"

	useEffect(() => {
		const svg = eyesRef.current
		if (!running || !svg) return
		const groups = [...svg.querySelectorAll("[data-eye-gaze]")]
		let frame = 0
		const step = () => {
			current.current = easeGaze(current.current, target.current)
			applyGaze(groups, current.current)
			frame = requestAnimationFrame(step)
		}
		frame = requestAnimationFrame(step)
		return () => cancelAnimationFrame(frame)
	}, [running])

	useEffect(() => {
		if (!trackPointer) return
		const onMove = (event: PointerEvent) => {
			const svg = eyesRef.current
			if (!svg) return
			const rect = svg.getBoundingClientRect()
			target.current = pointerGaze(
				event.clientX - (rect.left + rect.width / 2),
				event.clientY - (rect.top + rect.height / 2),
			)
		}
		window.addEventListener("pointermove", onMove)
		return () => window.removeEventListener("pointermove", onMove)
	}, [trackPointer])

	useEffect(() => {
		if (!running || !thinking) return
		let index = 0
		let timer: ReturnType<typeof setTimeout> | undefined
		const glance = () => {
			target.current = saccadeTarget(index)
			index += 1
			timer = setTimeout(glance, saccadeDelay(Math.random()))
		}
		glance()
		return () => clearTimeout(timer)
	}, [running, thinking])

	useEffect(() => {
		if (!reducedMotion && recentersOn(state)) target.current = GAZE_CENTER
	}, [state, reducedMotion])

	useEffect(() => {
		if (!blinking) return
		let timer: ReturnType<typeof setTimeout> | undefined
		const schedule = () => {
			timer = setTimeout(() => {
				const lids = [...(eyesRef.current?.querySelectorAll("[data-eye-lid]") ?? [])]
				playBlink(lids, isDoubleBlink(Math.random()))
				schedule()
			}, nextBlinkDelay(Math.random()))
		}
		schedule()
		return () => clearTimeout(timer)
	}, [blinking])

	useEffect(() => {
		const body = bodyRef.current
		if (reducedMotion || !body) return
		if (state === "done") playLanding(body)
		if (state === "error") playShake(body)
	}, [state, reducedMotion])

	return { bodyRef, eyesRef }
}
