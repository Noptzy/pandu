import { useOnline } from "@web/libs/network/use-online.ts"
import type { ReactElement } from "react"

export const OFFLINE_TEXT = "Kamu sedang offline. Data yang tampil mungkin belum terbaru."

export function OfflineBanner(): ReactElement | null {
	const online = useOnline()
	if (online) return null
	return (
		<p
			role="status"
			className="fixed inset-x-3 top-3 z-[60] mx-auto w-fit rounded-[10px] border border-border-strong bg-surface px-4 py-2 text-[13px] text-text shadow-md"
		>
			{OFFLINE_TEXT}
		</p>
	)
}
