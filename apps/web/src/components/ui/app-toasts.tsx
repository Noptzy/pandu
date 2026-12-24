import type { ReactElement } from "react"
import { Icon } from "./icon.tsx"
import { ToastViewport } from "./toast.tsx"

const icons = {
	success: <Icon name="ok" size={18} />,
	info: <Icon name="info" size={18} />,
	danger: <Icon name="alert" size={18} />,
	close: <Icon name="x" size={15} />,
}

export function AppToasts(): ReactElement {
	return <ToastViewport icons={icons} />
}
