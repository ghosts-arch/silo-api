CREATE TABLE IF NOT EXISTS scans (
    uuid TEXT PRIMARY KEY NOT NULL,
    dlc TEXT NOT NULL,
    product TEXT NOT NULL,
    created_at INT NOT NULL DEFAULT (strftime('%s', 'now'))
);
