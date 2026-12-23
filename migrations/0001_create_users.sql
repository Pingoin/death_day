-- One row per person tracked in the app.
CREATE TABLE users (
    id         TEXT PRIMARY KEY NOT NULL, -- UUID v4
    name       TEXT NOT NULL,
    gender     INTEGER NOT NULL,          -- 0 = male, 1 = female
    birth_date TEXT NOT NULL              -- local time, no offset: YYYY-MM-DDTHH:MM:SS
);
