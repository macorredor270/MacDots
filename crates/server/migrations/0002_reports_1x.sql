CREATE TABLE IF NOT EXISTS fallos(firma TEXT PRIMARY KEY, origen TEXT, version TEXT,
  mensaje TEXT, pila TEXT, sistema TEXT, veces INTEGER, primero REAL, ultimo REAL,
  issue TEXT DEFAULT '', avisado INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS fallos_equipos(firma TEXT, equipo TEXT, PRIMARY KEY(firma, equipo));
CREATE TABLE IF NOT EXISTS compat(equipo TEXT, version TEXT, modelo TEXT, cpu TEXT, gpu TEXT,
  distro TEXT, arranque TEXT, resultado TEXT, fases TEXT, t REAL, PRIMARY KEY(equipo, version));
CREATE TABLE IF NOT EXISTS incidencias_dia(dia TEXT PRIMARY KEY, n INTEGER);
