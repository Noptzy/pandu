use sea_orm_migration::prelude::*;

const UP: &[&str] = &[
    "SET LOCAL lock_timeout = '5s'",
    "CREATE TABLE area (
        id smallint PRIMARY KEY CHECK (id >= 0),
        name text NOT NULL CONSTRAINT area_name_unique UNIQUE CHECK (btrim(name) <> ''),
        population integer NOT NULL CHECK (population >= 0),
        area_m2 bigint NOT NULL CHECK (area_m2 > 0),
        count_cafe integer NOT NULL CHECK (count_cafe >= 0),
        count_restaurant integer NOT NULL CHECK (count_restaurant >= 0),
        count_snack integer NOT NULL CHECK (count_snack >= 0),
        geometry jsonb NOT NULL CHECK (jsonb_typeof(geometry) = 'object'),
        created_at timestamptz NOT NULL DEFAULT now(),
        updated_at timestamptz NOT NULL DEFAULT now()
    )",
    "CREATE TABLE area_factor (
        area_id smallint NOT NULL REFERENCES area (id) ON DELETE CASCADE,
        profile text NOT NULL CHECK (profile IN ('coffee', 'eatery')),
        factor_d integer NOT NULL CHECK (factor_d BETWEEN 0 AND 1000000),
        factor_f integer NOT NULL CHECK (factor_f BETWEEN 0 AND 1000000),
        factor_p integer NOT NULL CHECK (factor_p BETWEEN 0 AND 1000000),
        factor_k integer NOT NULL CHECK (factor_k BETWEEN 0 AND 1000000),
        factor_a integer NOT NULL CHECK (factor_a BETWEEN 0 AND 1000000),
        factor_g integer NOT NULL CHECK (factor_g BETWEEN 0 AND 1000000),
        confidence text NOT NULL CHECK (btrim(confidence) <> ''),
        competitors integer NOT NULL CHECK (competitors >= 0),
        competitors_certain integer NOT NULL
            CHECK (competitors_certain >= 0 AND competitors_certain <= competitors),
        potential_customers integer NOT NULL CHECK (potential_customers >= 0),
        reasons text[] NOT NULL,
        risks text[] NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now(),
        updated_at timestamptz NOT NULL DEFAULT now(),
        PRIMARY KEY (area_id, profile)
    )",
    "CREATE TABLE fnb_point (
        id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        category text NOT NULL CHECK (category IN ('cafe', 'restaurant', 'snack')),
        name text NOT NULL,
        lon double precision NOT NULL CHECK (lon BETWEEN -180 AND 180),
        lat double precision NOT NULL CHECK (lat BETWEEN -90 AND 90),
        created_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT fnb_point_natural_key UNIQUE (category, name, lon, lat)
    )",
    "CREATE TABLE crowd_puller (
        id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        kind text NOT NULL CHECK (kind IN ('campus', 'office', 'mall', 'school')),
        name text NOT NULL,
        lon double precision NOT NULL CHECK (lon BETWEEN -180 AND 180),
        lat double precision NOT NULL CHECK (lat BETWEEN -90 AND 90),
        created_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT crowd_puller_natural_key UNIQUE (kind, name, lon, lat)
    )",
];

const DOWN: &[&str] = &[
    "SET LOCAL lock_timeout = '5s'",
    "DROP TABLE IF EXISTS crowd_puller",
    "DROP TABLE IF EXISTS fnb_point",
    "DROP TABLE IF EXISTS area_factor",
    "DROP TABLE IF EXISTS area",
];

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        run_all(manager, UP).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        run_all(manager, DOWN).await
    }
}

async fn run_all(manager: &SchemaManager<'_>, statements: &[&str]) -> Result<(), DbErr> {
    let connection = manager.get_connection();
    for statement in statements {
        connection.execute_unprepared(statement).await?;
    }
    Ok(())
}
