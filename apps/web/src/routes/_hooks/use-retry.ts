import { useRouter } from "@tanstack/react-router"

export function useRetry(reset: () => void) {
	const router = useRouter()

	return () => {
		reset()
		void router.invalidate()
	}
}
