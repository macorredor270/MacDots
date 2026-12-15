FROM python:3.14-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt \
 && useradd -r -u 10001 -M macdots && mkdir /datos && chown macdots /datos
COPY comunidad.py informes.py moderar.py avisador.py ./
ENV DATOS=/datos PYTHONDONTWRITEBYTECODE=1
USER macdots
EXPOSE 8787
HEALTHCHECK --interval=60s CMD ["python3", "-c", "import urllib.request; urllib.request.urlopen('http://127.0.0.1:8787/salud', timeout=5)"]
CMD ["python3", "comunidad.py"]
