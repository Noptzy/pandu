import { createFileRoute } from "@tanstack/react-router"
import { PetaError } from "./_components/peta-error.tsx"
import { PetaPage } from "./_components/peta-page.tsx"
import { PetaSkeleton } from "./_components/peta-skeleton.tsx"
import { loadPetaList } from "./_data/peta-loader.ts"
import { petaSearchSchema } from "./_schema/peta-search.ts"
import { enterPeta } from "./_stores/peta-session.ts"

export const Route = createFileRoute("/peta/")({
	validateSearch: petaSearchSchema,
	loader: ({ context }) => loadPetaList(context.queryClient),
	onEnter: enterPeta,
	pendingComponent: PetaSkeleton,
	pendingMs: 0,
	errorComponent: PetaError,
	component: PetaPage,
})
