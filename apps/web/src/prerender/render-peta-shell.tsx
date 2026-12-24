import { PetaSkeleton } from "@web/routes/peta/_components/peta-skeleton.tsx"
import { renderToStaticMarkup } from "react-dom/server"

export function renderPetaShell(): string {
	return renderToStaticMarkup(<PetaSkeleton />)
}
