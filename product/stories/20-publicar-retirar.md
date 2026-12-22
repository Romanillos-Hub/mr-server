<!-- título: Publicar o retirar un comentario · actividad: Revisar comentarios · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero publicar o retirar un comentario, para decidir qué se ve.

## Criterios de aceptación

```gherkin
# language: es
Característica: Publicar o retirar un comentario
  Como persona que administra,
  quiero publicar o retirar un comentario,
  para decidir qué se ve.

  Antecedentes:
    Dado que "Lavadero" tiene un comentario de "Ada"

  Escenario: Publico un comentario pendiente
    Dado que soy quien administra y el comentario está pendiente
    Cuando lo publico
    Entonces cualquiera lo ve en "Lavadero"

  Escenario: Retiro un comentario publicado
    Dado que soy quien administra y el comentario está publicado
    Cuando lo retiro
    Entonces vuelve a estar pendiente
    Y quien no administra ve que no existe

  Esquema del escenario: Repetir la acción no cambia nada
    Dado que soy quien administra y el comentario está <estado>
    Cuando lo <acción> otra vez
    Entonces sigue <estado> sin error

    Ejemplos:
      | estado    | acción  |
      | publicado | publico |
      | pendiente | retiro  |

  Escenario: No puedo publicar un comentario borrado
    Dado que soy quien administra y el comentario se ha borrado
    Cuando intento publicarlo
    Entonces veo que ya no existe

  Esquema del escenario: Sin administrar no se publica ni se retira
    Dado que <quién soy>
    Cuando intento <acción> el comentario
    Entonces <respuesta>
    Y su estado no cambia

    Ejemplos:
      | quién soy                               | acción    | respuesta                |
      | no he entrado                           | publicar  | veo que tengo que entrar |
      | no he entrado                           | retirar   | veo que tengo que entrar |
      | he entrado sin el rol de administración | publicar  | veo que no tengo permiso |
      | he entrado sin el rol de administración | retirar   | veo que no tengo permiso |
```

## Pantallas y estados

- Comentarios: guardando, error, ya no existe.

## Fuera de alcance

- Editar el texto, y avisar a quien lo escribió.
