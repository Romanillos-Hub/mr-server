<!-- título: Borrar un comentario · actividad: Revisar comentarios · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero borrar un comentario, para eliminar el spam y lo que no quiero guardar.

## Criterios de aceptación

```gherkin
# language: es
Característica: Borrar un comentario
  Como persona que administra,
  quiero borrar un comentario,
  para eliminar el spam y lo que no quiero guardar.

  Antecedentes:
    Dado que "Lavadero" tiene un comentario de "Ada"

  Esquema del escenario: Borro un comentario en cualquier estado
    Dado que soy quien administra y el comentario está <estado>
    Cuando lo borro y confirmo
    Entonces desaparece también de la administración

    Ejemplos:
      | estado    |
      | pendiente |
      | publicado |

  Escenario: Si no confirmo, no se borra
    Dado que soy quien administra
    Cuando empiezo a borrarlo y lo cancelo
    Entonces sigue como estaba

  Escenario: Borrar dos veces avisa de que ya no existe
    Dado que soy quien administra y el comentario ya se ha borrado
    Cuando intento borrarlo otra vez
    Entonces veo que ya no existe

  Esquema del escenario: Sin administrar no se borra
    Dado que <quién soy> y el comentario está publicado
    Cuando intento borrarlo
    Entonces <respuesta>
    Y sigue existiendo

    Ejemplos:
      | quién soy                               | respuesta                |
      | no he entrado                           | veo que tengo que entrar |
      | he entrado sin el rol de administración | veo que no tengo permiso |
```

## Pantallas y estados

- Confirmación de borrado.

## Fuera de alcance

- Recuperar un comentario borrado.
