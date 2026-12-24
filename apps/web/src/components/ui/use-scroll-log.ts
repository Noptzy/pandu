import { useEffect, useLayoutEffect, useRef, useState } from "react"

export const SCROLL_AREA = "data-scroll-area"
export const SCROLL_ANCHOR = "data-scroll-anchor"

const FOLLOW_WITHIN = 100
const FAR_FROM_END = 160
const ANCHOR_SPACE = 16

function toEnd(area: HTMLElement | null, behavior: ScrollBehavior = "auto"): void {
	area?.scrollTo?.({ top: area.scrollHeight, behavior })
}

function toLastAnchor(area: HTMLElement | null): void {
	const anchors = area?.querySelectorAll(`[${SCROLL_ANCHOR}]`)
	const last = anchors && anchors.length > 1 ? anchors[anchors.length - 1] : null
	const offset =
		area && last
			? last.getBoundingClientRect().top - area.getBoundingClientRect().top + area.scrollTop
			: ANCHOR_SPACE
	area?.scrollTo?.({ top: offset - ANCHOR_SPACE })
}

function prefersStill(): boolean {
	return window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? true
}

export function useScrollLog(startedKey: number, openedKey: number) {
	const areaRef = useRef<HTMLDivElement>(null)
	const contentRef = useRef<HTMLDivElement>(null)
	const follows = useRef(true)
	const [isFar, setFar] = useState(false)

	useLayoutEffect(() => {
		if (startedKey < 0) return
		follows.current = true
		toEnd(areaRef.current)
	}, [startedKey])

	useLayoutEffect(() => {
		if (openedKey <= 0) return
		follows.current = false
		toLastAnchor(areaRef.current)
	}, [openedKey])

	useEffect(() => {
		const content = contentRef.current
		if (!content || typeof ResizeObserver === "undefined") return
		const observer = new ResizeObserver(() => {
			if (follows.current) toEnd(areaRef.current)
		})
		observer.observe(content)
		return () => observer.disconnect()
	}, [])

	return {
		areaRef,
		contentRef,
		isFar,
		onScroll: () => {
			const area = areaRef.current
			if (!area) return
			const left = area.scrollHeight - area.scrollTop - area.clientHeight
			follows.current = left < FOLLOW_WITHIN
			setFar(left >= FAR_FROM_END)
		},
		jumpToEnd: () => {
			follows.current = true
			toEnd(areaRef.current, prefersStill() ? "auto" : "smooth")
		},
	}
}
