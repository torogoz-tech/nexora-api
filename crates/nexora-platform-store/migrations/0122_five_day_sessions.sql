ALTER TABLE sessions
    ALTER COLUMN absolute_expires_at SET DEFAULT (clock_timestamp() + interval '5 days');
