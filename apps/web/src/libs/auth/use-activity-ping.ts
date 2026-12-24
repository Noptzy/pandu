import { useMutation } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import { dismissToast } from "@web/components/ui/toast-store.ts"
import { api } from "@web/libs/api"
import { useEffect } from "react"
import { authKeys } from "./keys.ts"

export const ACTIVITY_THROTTLE_MS = 60_000
export const SESSION_WARNING_AFTER_MS = 25 * 60_000
export const SESSION_WARNING_TOAST = {
	kind: "danger",
	title: "Sesi habis dalam 5 menit",
	text: "Klik atau ketik di mana saja agar tetap masuk.",
} as const

const ACTIVITY_EVENTS = ["pointerdown", "keydown", "wheel", "touchstart"] as const
const LISTEN_OPTIONS = { capture: true, passive: true } as const

export function useActivityPing(): void {
	const { mutate } = useMutation({
		mutationKey: authKeys.activity,
		gcTime: 0,
		mutationFn: async () => {
			const { error } = await api.POST("/auth/activity")
			if (error) throw error
		},
	})

	useEffect(() => {
		let sentAt = Number.NEGATIVE_INFINITY
		let timer: ReturnType<typeof setTimeout> | undefined
		let warning: string | undefined
		function disarm(): void {
			clearTimeout(timer)
			if (warning) dismissToast(warning)
			warning = undefined
		}
		function arm(): void {
			disarm()
			timer = setTimeout(() => {
				warning = pushToast(SESSION_WARNING_TOAST)
			}, SESSION_WARNING_AFTER_MS)
		}
		function ping(): void {
			const now = Date.now()
			if (now - sentAt < ACTIVITY_THROTTLE_MS) return
			sentAt = now
			mutate()
			arm()
		}
		arm()
		for (const name of ACTIVITY_EVENTS) window.addEventListener(name, ping, LISTEN_OPTIONS)
		return () => {
			disarm()
			for (const name of ACTIVITY_EVENTS) window.removeEventListener(name, ping, LISTEN_OPTIONS)
		}
	}, [mutate])
}
