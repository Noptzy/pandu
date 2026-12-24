const EDITABLE = "input, textarea, select, [contenteditable='true']"

export function isEditableTarget(target: EventTarget | null): boolean {
	return target instanceof Element && target.closest(EDITABLE) !== null
}
