COPY INTO dst FROM (SELECT (SELECT $1 FROM $$@src/$$) FROM @input)
