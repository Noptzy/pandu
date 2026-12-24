import { gazeTransform } from "./orb-gaze.ts"
import type { GazePoint } from "./orb-types.ts"

const EASE_OUT = "cubic-bezier(.23,1,.32,1)"

const BLINK_KEYFRAMES: Keyframe[] = [
	{ transform: "scaleY(1)" },
	{ transform: "scaleY(.08)", offset: 0.3 },
	{ transform: "scaleY(1)" },
]

const LANDING_KEYFRAMES: Keyframe[] = [
	{ transform: "translateY(0) scale(1,1)" },
	{ transform: "translateY(3%) scale(1.08,.9)", offset: 0.12 },
	{ transform: "translateY(-9%) scale(.94,1.08)", offset: 0.4 },
	{ transform: "translateY(0) scale(1.04,.95)", offset: 0.62 },
	{ transform: "translateY(0) scale(1,1)" },
]

const SHAKE_KEYFRAMES: Keyframe[] = [
	{ transform: "rotate(0)" },
	{ transform: "rotate(-11deg)" },
	{ transform: "rotate(9deg)" },
	{ transform: "rotate(-5deg)" },
	{ transform: "rotate(0)" },
]

export function nextBlinkDelay(random: number): number {
	return 3200 + random * 2600
}

export function isDoubleBlink(random: number): boolean {
	return random < 0.25
}

function animateIfSupported(
	element: Element,
	keyframes: Keyframe[],
	options: KeyframeAnimationOptions,
): Animation | null {
	return typeof element.animate === "function" ? element.animate(keyframes, options) : null
}

export function playBlink(lids: readonly Element[], double: boolean): void {
	for (const lid of lids) {
		const first = animateIfSupported(lid, BLINK_KEYFRAMES, { duration: 230, easing: EASE_OUT })
		if (first && double) {
			first.onfinish = () => animateIfSupported(lid, BLINK_KEYFRAMES, { duration: 230 })
		}
	}
}

export function playLanding(body: Element): void {
	animateIfSupported(body, LANDING_KEYFRAMES, { duration: 850, easing: EASE_OUT })
}

export function playShake(body: Element): void {
	animateIfSupported(body, SHAKE_KEYFRAMES, { duration: 1050 })
}

export function applyGaze(groups: readonly Element[], point: GazePoint): void {
	const transform = gazeTransform(point)
	for (const group of groups) group.setAttribute("transform", transform)
}
