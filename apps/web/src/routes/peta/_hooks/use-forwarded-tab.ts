import { getRouteApi } from "@tanstack/react-router"
import { useLayoutEffect } from "react"
import { mapActions } from "../_stores/map-store.ts"

const petaRoute = getRouteApi("/peta/")

export function useForwardedTab(): void {
	const forwarded = petaRoute.useSearch().tanya

	useLayoutEffect(() => {
		if (forwarded !== undefined) mapActions.setTab("asisten")
	}, [forwarded])
}
