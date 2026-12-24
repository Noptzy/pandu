import { createDialKit, createDialRoot } from "dialkit/vanilla"
import "dialkit/vanilla/styles.css"
import { RASA } from "./rasa.ts"
import { setRasa } from "./rasa-store.ts"

export function mountRasaDialKit(): () => void {
	const root = createDialRoot({ position: "bottom-right", defaultOpen: false })
	const dial = createDialKit("Rasa landing", RASA, { id: "rasa-landing" })
	const stop = dial.subscribe(setRasa)
	return () => {
		stop()
		dial.destroy()
		root.destroy()
	}
}
