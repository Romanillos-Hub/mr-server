<!-- título: Ver los comentarios pendientes · actividad: Revisar comentarios · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero ver qué comentarios esperan revisión, para decidir sobre ellos.

## Criterios de aceptación

```gherkin
# language: es
Característica: Ver los comentarios pendientes
  Como persona que administra,
  quiero ver qué comentarios esperan revisión,
  para decidir sobre ellos.

  Escenario: Veo todos los comentarios con su estado
    Dado que soy quien administra y hay comentarios pendientes y publicados de varios vídeos
    Cuando abro los comentarios
    Entonces veo de cada uno su nombre, texto, vídeo y si está publicado

  Escenario: Filtro los pendientes
    Dado que soy quien administra y hay comentarios pendientes y publicados
    Cuando filtro los pendientes
    Entonces solo veo los pendientes, del más antiguo al más reciente

  Escenario: Llego a todos los pendientes aunque sean muchos
    Dado que soy quien administra y hay más pendientes de los que llegan en una tanda
    Cuando filtro los pendientes
    Entonces puedo llegar a todos

  Escenario: Sin pendientes, se me dice
    Dado que soy quien administra y no hay comentarios pendientes
    Cuando filtro los pendientes
    Entonces veo que no hay nada por revisar

  Esquema del escenario: Sin administrar no hay lista de pendientes
    Dado que <quién soy> y hay un comentario pendiente
    Cuando pido los comentarios pendientes
    Entonces no aparece ningún comentario pendiente

    Ejemplos:
      | quién soy                               |
      | no he entrado                           |
      | he entrado sin el rol de administración |
```

## Pantallas y estados

- Comentarios: vacía, sin pendientes, cargando, error, sin permiso.

## Fuera de alcance

- Avisos por correo cuando llega un comentario.
