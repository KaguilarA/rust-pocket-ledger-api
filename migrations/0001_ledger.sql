CREATE TABLE expenses (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL CHECK(length(trim(title)) BETWEEN 1 AND 80),
    cents INTEGER NOT NULL CHECK(cents BETWEEN 1 AND 99999999),
    category TEXT NOT NULL CHECK(category IN ('Comida', 'Transporte', 'Hogar', 'Ocio', 'Otros')),
    date TEXT NOT NULL
);
CREATE INDEX expenses_date_category ON expenses(date, category);
CREATE TABLE budgets (
    month TEXT PRIMARY KEY,
    budget_cents INTEGER NOT NULL CHECK(budget_cents BETWEEN 1 AND 99999999)
);
