-- Gameplay state lives exclusively in complete session checkpoints and ordered inputs.
CREATE TABLE IF NOT EXISTS releases (
    release_id text PRIMARY KEY,
    manifest_digest text NOT NULL,
    engine_identity text NOT NULL,
    artifact_path text NOT NULL
);
CREATE TABLE IF NOT EXISTS runtime_builds (
    build_id text PRIMARY KEY,
    engine_identity text NOT NULL,
    executable_path text NOT NULL
);
CREATE TABLE IF NOT EXISTS realm_head (
    realm text PRIMARY KEY,
    runtime_build_id text NOT NULL REFERENCES runtime_builds,
    epoch bigint NOT NULL CHECK (epoch > 0),
    position bigint NOT NULL CHECK (position >= 0),
    next_order bigint NOT NULL CHECK (next_order >= 0 AND next_order <= 4294967295),
    release_id text NOT NULL REFERENCES releases,
    checkpoint bigint,
    horizon bytea NOT NULL,
    execution_digest bytea NOT NULL CHECK (octet_length(execution_digest) = 32),
    mode text NOT NULL CHECK (mode IN ('running','paused','draining','recovering')),
    last_commit timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE TABLE IF NOT EXISTS checkpoints (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    realm text NOT NULL REFERENCES realm_head,
    position bigint NOT NULL,
    epoch bigint NOT NULL,
    release_id text NOT NULL REFERENCES releases,
    snapshot bytea NOT NULL CHECK (octet_length(snapshot) <= 134217728),
    snapshot_digest bytea NOT NULL CHECK (octet_length(snapshot_digest) = 32),
    execution_digest bytea NOT NULL CHECK (octet_length(execution_digest) = 32),
    UNIQUE (realm, id)
);
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'realm_checkpoint_binding') THEN
        ALTER TABLE realm_head ADD CONSTRAINT realm_checkpoint_binding FOREIGN KEY (realm, checkpoint) REFERENCES checkpoints (realm, id) DEFERRABLE INITIALLY DEFERRED;
    END IF;
END $$;
CREATE TABLE IF NOT EXISTS command_requests (
    realm text NOT NULL REFERENCES realm_head,
    principal text NOT NULL,
    request_id text NOT NULL,
    payload_digest bytea NOT NULL CHECK (octet_length(payload_digest) = 32),
    payload bytea NOT NULL CHECK (octet_length(payload) <= 8388608),
    state text NOT NULL CHECK (state IN ('received','accepted','applied','rejected','superseded','expired')),
    normalized_order bigint,
    position bigint,
    reason text,
    result bytea,
    PRIMARY KEY (realm, principal, request_id),
    UNIQUE (realm, normalized_order)
);
CREATE INDEX IF NOT EXISTS pending_requests ON command_requests (realm, state, principal, request_id) WHERE state IN ('received','accepted');
CREATE TABLE IF NOT EXISTS journal_batches (
    realm text NOT NULL REFERENCES realm_head,
    position bigint NOT NULL,
    epoch bigint NOT NULL,
    release_id text NOT NULL REFERENCES releases,
    payload bytea NOT NULL CHECK (octet_length(payload) <= 8388608),
    payload_digest bytea NOT NULL CHECK (octet_length(payload_digest) = 32),
    execution_digest bytea NOT NULL CHECK (octet_length(execution_digest) = 32),
    PRIMARY KEY (realm, position)
);
CREATE TABLE IF NOT EXISTS outbox (
    realm text NOT NULL,
    position bigint NOT NULL,
    ordinal integer NOT NULL,
    principal text NOT NULL,
    payload bytea NOT NULL CHECK (octet_length(payload) <= 8388608),
    delivered boolean NOT NULL DEFAULT false,
    PRIMARY KEY (realm, position, ordinal),
    FOREIGN KEY (realm, position) REFERENCES journal_batches
);
CREATE INDEX IF NOT EXISTS undelivered_outbox ON outbox (realm, position, ordinal) WHERE NOT delivered;
CREATE TABLE IF NOT EXISTS control_grants (
    realm text NOT NULL REFERENCES realm_head,
    actor bigint NOT NULL CHECK (actor >= 0 AND actor <= 4294967295),
    principal text NOT NULL,
    generation bigint NOT NULL CHECK (generation > 0 AND generation <= 4294967295),
    active boolean NOT NULL,
    PRIMARY KEY (realm, actor)
);
CREATE TABLE IF NOT EXISTS controller_profiles (
    realm text NOT NULL REFERENCES realm_head,
    profile text NOT NULL CHECK (profile ~ '^[A-Za-z0-9._-]{1,128}$'),
    actor bigint NOT NULL CHECK (actor >= 0 AND actor <= 4294967295),
    PRIMARY KEY (realm, profile),
    UNIQUE (realm, actor)
);
CREATE TABLE IF NOT EXISTS profile_join_requests (
    realm text NOT NULL REFERENCES realm_head,
    profile text NOT NULL CHECK (profile ~ '^[A-Za-z0-9._-]{1,128}$'),
    request_id text NOT NULL CHECK (request_id ~ '^[A-Za-z0-9._-]{1,128}$'),
    payload_digest bytea NOT NULL CHECK (octet_length(payload_digest) = 32),
    receipt bytea NOT NULL CHECK (octet_length(receipt) <= 65536),
    PRIMARY KEY (realm, profile, request_id)
);
CREATE TABLE IF NOT EXISTS ownership_history (
    realm text NOT NULL REFERENCES realm_head,
    epoch bigint NOT NULL,
    resumed_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    frozen_since timestamptz NOT NULL,
    horizon bytea NOT NULL,
    PRIMARY KEY (realm, epoch)
);
