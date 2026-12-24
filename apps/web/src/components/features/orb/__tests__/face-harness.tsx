import { act, fireEvent } from "@testing-library/react"
import { afterEach, beforeEach, vi } from "vitest"
import { type FaceOptions, useOrbFace } from "../use-orb-face.ts"
import { installFakeFrames } from "./fake-frames.ts"
import { stubAnimate } from "./fake-observers.ts"

export const BASE: FaceOptions = {
	state: "idle",
	gaze: true,
	reducedMotion: false,
	tabVisible: true,
}

export const harness = {} as {
	frames: ReturnType<typeof installFakeFrames>
	animation: ReturnType<typeof stubAnimate>
}

export function Probe(props: FaceOptions) {
	const face = useOrbFace(props)
	return (
		<span ref={face.bodyRef} data-testid="body">
			<svg ref={face.eyesRef} aria-hidden="true">
				<g data-eye-gaze="" data-testid="gaze" />
				<g data-eye-gaze="" />
				<g data-eye-lid="" />
				<g data-eye-lid="" />
			</svg>
		</span>
	)
}

export function gazeOf(container: HTMLElement) {
	return container.querySelector("[data-eye-gaze]")?.getAttribute("transform")
}

export function lookAt(x: number, y: number) {
	fireEvent(window, new MouseEvent("pointermove", { clientX: x, clientY: y }))
}

export function settle(times = 40) {
	for (let step = 0; step < times; step += 1) act(() => harness.frames.flush(step))
}

export function installFaceHarness() {
	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		harness.frames = installFakeFrames()
		harness.animation = stubAnimate()
		vi.spyOn(Math, "random").mockReturnValue(0)
	})

	afterEach(() => {
		vi.useRealTimers()
		vi.restoreAllMocks()
		vi.unstubAllGlobals()
		harness.animation.restore()
	})
}
