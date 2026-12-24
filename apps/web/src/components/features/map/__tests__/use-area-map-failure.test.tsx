import { render } from "@testing-library/react"
import type { ReactElement } from "react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import type { AreaMapProps } from "../map-types.ts"
import { useAreaMap } from "../use-area-map.ts"
import { FakeMap, resetFakes } from "./fake-maplibre.ts"
import { options } from "./map-fixtures.ts"
import { settleImport } from "./settle-import.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

const root = document.documentElement

function Harness(props: AreaMapProps) {
	const view = useAreaMap(props)
	return <div ref={view.containerRef} data-testid="peta" />
}

function props(overrides: Partial<AreaMapProps> = {}): AreaMapProps {
	return { ...options(), ...overrides }
}

async function mount(node: ReactElement) {
	const view = render(node)
	await settleImport()
	return view
}

beforeEach(() => {
	resetFakes()
	vi.useFakeTimers()
	root.classList.remove("dark")
})

afterEach(() => {
	root.classList.remove("dark")
	vi.useRealTimers()
})

describe("kegagalan memuat", () => {
	it("memanggil onFailed bila peta tidak bisa dibuat, misalnya tanpa WebGL", async () => {
		const onFailed = vi.fn()
		FakeMap.failWith = new Error("Failed to initialize WebGL")
		await mount(<Harness {...props({ onFailed })} />)
		expect(onFailed).toHaveBeenCalledTimes(1)
	})

	it("tidak memanggil onFailed setelah komponen dilepas", async () => {
		const onFailed = vi.fn()
		FakeMap.failWith = new Error("Failed to initialize WebGL")
		const view = render(<Harness {...props({ onFailed })} />)
		view.unmount()
		await settleImport()
		expect(onFailed).not.toHaveBeenCalled()
	})

	it("tidak gagal bila onFailed tidak diberikan", async () => {
		FakeMap.failWith = new Error("Failed to initialize WebGL")
		await expect(mount(<Harness {...props()} />)).resolves.toBeDefined()
	})
})
