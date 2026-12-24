import { useEffect, useRef, useState } from "react"
import { SCROLL_AREA } from "./use-scroll-log.ts"

const MARGIN = "300px 0px"

export function useNearView() {
	const targetRef = useRef<HTMLDivElement>(null)
	const [isNear, setNear] = useState(() => typeof IntersectionObserver === "undefined")

	useEffect(() => {
		const target = targetRef.current
		if (!target || typeof IntersectionObserver === "undefined") return
		const observer = new IntersectionObserver(
			(entries) => setNear(entries.at(-1)?.isIntersecting ?? false),
			{ root: target.closest(`[${SCROLL_AREA}]`), rootMargin: MARGIN },
		)
		observer.observe(target)
		return () => observer.disconnect()
	}, [])

	return { targetRef, isNear }
}
