import { useEffect, useRef } from "react"
import type { AreaMapController, AreaMapProps } from "./map-types.ts"

const LETTER_SEPARATOR = ","

function parseLetters(key: string): readonly number[] {
	return key.split(LETTER_SEPARATOR).filter(Boolean).map(Number)
}

function mark(controller: AreaMapController, props: AreaMapProps): void {
	if (props.letterIds) controller.letters(props.letterIds)
	if (props.selectedId !== undefined) controller.select(props.selectedId)
}

export function useAreaMap(props: AreaMapProps) {
	const containerRef = useRef<HTMLDivElement>(null)
	const controllerRef = useRef<AreaMapController | null>(null)
	const latest = useRef(props)
	const { areas, metrics, fnb, pullers, mode, layers, selectedId } = props
	const letterKey = props.letterIds?.join(LETTER_SEPARATOR)

	useEffect(() => {
		latest.current = props
	})

	useEffect(() => {
		const container = containerRef.current
		if (!container) return
		let cancelled = false
		import("./map-controller.ts")
			.then(({ createMapController }) => {
				if (cancelled) return
				const controller = createMapController(container, {
					...latest.current,
					onSelect: (id) => latest.current.onSelect?.(id),
					onHover: (id) => latest.current.onHover?.(id),
					onFallback: () => latest.current.onFallback?.(),
				})
				controllerRef.current = controller
				mark(controller, latest.current)
				latest.current.onReady?.(controller)
			})
			.catch(() => {
				if (!cancelled) latest.current.onFailed?.()
			})
		return () => {
			cancelled = true
			controllerRef.current?.destroy()
			controllerRef.current = null
		}
	}, [])

	useEffect(() => {
		controllerRef.current?.setData({ areas, metrics, fnb, pullers })
	}, [areas, metrics, fnb, pullers])

	useEffect(() => {
		controllerRef.current?.mode(mode)
	}, [mode])

	useEffect(() => {
		if (layers) controllerRef.current?.layers(layers)
	}, [layers])

	useEffect(() => {
		if (selectedId !== undefined) controllerRef.current?.select(selectedId)
	}, [selectedId])

	useEffect(() => {
		if (letterKey !== undefined) controllerRef.current?.letters(parseLetters(letterKey))
	}, [letterKey])

	return { containerRef }
}
