import { QueryClientProvider } from "@tanstack/react-query"
import { RouterProvider } from "@tanstack/react-router"
import { createAppRouter } from "@web/router"
import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import "@web/styles.css"

const container = document.getElementById("root")

if (!container) {
	throw new Error("Elemen root tidak ditemukan")
}

const { router, queryClient } = createAppRouter()

createRoot(container).render(
	<StrictMode>
		<QueryClientProvider client={queryClient}>
			<RouterProvider router={router} />
		</QueryClientProvider>
	</StrictMode>,
)
