import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import type { AreaMapProps } from "./map-types.ts"
import { useAreaMap } from "./use-area-map.ts"

export function AreaMap(props: AreaMapProps): ReactElement {
	const view = useAreaMap(props)

	return (
		<section
			ref={view.containerRef}
			aria-label="Peta kecamatan"
			className={cn("size-full", props.className)}
		/>
	)
}
