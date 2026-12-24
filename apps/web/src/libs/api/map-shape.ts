import type { MapAreas, MapPoints } from "./area-types.ts"
import { malformedResponseError } from "./errors.ts"
import { isRecord } from "./is-record.ts"

function isCoordinate(value: unknown): boolean {
	return (
		Array.isArray(value) &&
		value.length >= 2 &&
		Number.isFinite(value[0]) &&
		Number.isFinite(value[1])
	)
}

function allMatch(value: unknown, test: (item: unknown) => boolean): boolean {
	return Array.isArray(value) && value.every(test)
}

function isRing(value: unknown): boolean {
	return allMatch(value, isCoordinate)
}

function isPolygon(value: unknown): boolean {
	return allMatch(value, isRing)
}

function isAreaGeometry(value: unknown): boolean {
	if (!isRecord(value)) return false
	if (value.type === "Polygon") return isPolygon(value.coordinates)
	return value.type === "MultiPolygon" && allMatch(value.coordinates, isPolygon)
}

function isAreaFeature(value: unknown): boolean {
	if (!isRecord(value) || !isRecord(value.properties)) return false
	const { id, name } = value.properties
	return Number.isInteger(id) && typeof name === "string" && isAreaGeometry(value.geometry)
}

function isPointFeature(value: unknown): boolean {
	if (!isRecord(value) || !isRecord(value.properties) || !isRecord(value.geometry)) return false
	return value.geometry.type === "Point" && isCoordinate(value.geometry.coordinates)
}

function isCollection(value: unknown, isFeature: (item: unknown) => boolean): boolean {
	return (
		isRecord(value) && value.type === "FeatureCollection" && allMatch(value.features, isFeature)
	)
}

export function isMapAreas(value: unknown): value is MapAreas {
	return isCollection(value, isAreaFeature)
}

export function isMapPoints(value: unknown): value is MapPoints {
	return isCollection(value, isPointFeature)
}

export function requireMapAreas(value: unknown): MapAreas {
	if (!isMapAreas(value)) throw malformedResponseError()
	return value
}

export function requireMapPoints(value: unknown): MapPoints {
	if (!isMapPoints(value)) throw malformedResponseError()
	return value
}
