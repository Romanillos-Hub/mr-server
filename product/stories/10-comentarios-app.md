<!-- título: Leer los comentarios en la app · actividad: Compartir un recuerdo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero ver en la página de un vídeo sus comentarios publicados, para leerlos mientras lo veo.

## Contexto

La app hoy no tiene comentarios. Muestra solo los publicados (historia 09).

## Criterios de aceptación

```gherkin
# language: es
Característica: Leer los comentarios en la app
  Como persona anónima,
  quiero ver en la página de un vídeo sus comentarios publicados,
  para leerlos mientras lo veo.

  Escenario: Veo los comentarios publicados del vídeo
    Dado que "Lavadero" tiene un comentario publicado de "Ada"
    Cuando abro "Lavadero" en la app
    Entonces veo el nombre "Ada" y su texto

  Escenario: Veo todos aunque lleguen en varias tandas
    Dado que "Lavadero" tiene más comentarios publicados de los que llegan en una tanda
    Cuando abro "Lavadero" en la app
    Entonces puedo llegar a todos

  Escenario: Sin comentarios, la app lo dice
    Dado que "Lavadero" no tiene comentarios publicados
    Cuando abro "Lavadero" en la app
    Entonces veo que todavía no hay comentarios

  Escenario: Si los comentarios fallan, el vídeo se ve igual
    Dado que los comentarios no se pueden cargar
    Cuando abro "Lavadero" en la app
    Entonces veo el vídeo, su descripción y su mapa
    Y veo que no se han podido cargar los comentarios y puedo reintentar
```

## Pantallas y estados

- Página de vídeo, zona de comentarios: cargando, vacía, error con reintento.

## Fuera de alcance

- Enviar un comentario (historia 11).
