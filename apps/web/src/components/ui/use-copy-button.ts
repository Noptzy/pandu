import { useEffect, useRef, useState } from "react"
import type { IconName } from "./icon-paths.ts"

export const COPY_NOTICE_MS = 1600

type CopyState = "idle" | "copied" | "failed"

const COPY_VIEWS: Record<CopyState, { icon: IconName; tip: string }> = {
	idle: { icon: "copy", tip: "Salin" },
	copied: { icon: "check", tip: "Tersalin" },
	failed: { icon: "x", tip: "Gagal menyalin" },
}

async function writeText(text: string): Promise<CopyState> {
	try {
		await navigator.clipboard.writeText(text)
		return "copied"
	} catch {
		return "failed"
	}
}

export function useCopyButton(text: string) {
	const [state, setState] = useState<CopyState>("idle")
	const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

	useEffect(
		() => () => {
			if (timer.current) clearTimeout(timer.current)
		},
		[],
	)

	return {
		...COPY_VIEWS[state],
		isIdle: state === "idle",
		copy: async () => {
			if (timer.current) clearTimeout(timer.current)
			setState(await writeText(text))
			timer.current = setTimeout(() => setState("idle"), COPY_NOTICE_MS)
		},
	}
}
