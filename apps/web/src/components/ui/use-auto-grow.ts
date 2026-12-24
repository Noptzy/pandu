import { type RefObject, useLayoutEffect, useRef } from "react"

type InputRef = RefObject<HTMLTextAreaElement | null>

export function useAutoGrow(
	externalRef: InputRef | undefined,
	isOn: boolean,
	value: string | undefined,
): InputRef {
	const ownRef = useRef<HTMLTextAreaElement>(null)
	const inputRef = externalRef ?? ownRef

	useLayoutEffect(() => {
		const input = inputRef.current
		if (!isOn || !input) return
		input.style.height = "auto"
		if (value) input.style.height = `${input.scrollHeight}px`
	}, [inputRef, isOn, value])

	return inputRef
}
