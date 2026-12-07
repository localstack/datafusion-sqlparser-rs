COPY INTO @dst FROM (SELECT $1 FROM $$@src/$$)
