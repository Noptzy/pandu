import type { ReactElement } from "react"
import { FileTrigger } from "react-aria-components"
import { Button, type ButtonProps } from "./button.tsx"

export type FilePickerProps = ButtonProps & {
	accept: readonly string[]
	onPick: (file: File) => void
}

export function FilePicker({ accept, onPick, ...button }: FilePickerProps): ReactElement {
	return (
		<FileTrigger
			acceptedFileTypes={[...accept]}
			onSelect={(files) => {
				const file = files?.[0]
				if (file) onPick(file)
			}}
		>
			<Button {...button} />
		</FileTrigger>
	)
}
