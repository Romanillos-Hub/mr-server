<!-- título: Comentar desde la app · actividad: Compartir un recuerdo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero escribir un comentario desde la página de un vídeo, para compartirlo sin salir de la app.

## Contexto

Un formulario corto, en castellano, con nombre y texto. Al enviar dice que lo publicaré cuando lo revise. Las reglas son las de las historias 07 y 08.

## Criterios de aceptación

```gherkin
# language: es
Característica: Comentar desde la app
  Como persona anónima,
  quiero escribir un comentario desde la página de un vídeo,
  para compartirlo sin salir de la app.

  Antecedentes:
    Dado que estoy en la página de "Lavadero" en la app

  Escenario: Envío un comentario y sé que está por revisar
    Cuando envío "Aquí lavaba mi abuela" con el nombre "Ada"
    Entonces veo que se publicará cuando se revise
    Y todavía no aparece en los comentarios

  Esquema del escenario: No se envía si falta algo o sobra longitud
    Cuando intento enviar un comentario <problema>
    Entonces veo qué tengo que corregir
    Y conservo lo que había escrito

    Ejemplos:
      | problema                  |
      | sin nombre                |
      | sin texto                 |
      | con un texto demasiado largo |

  Escenario: He enviado demasiados seguidos
    Dado que he llegado al máximo de envíos
    Cuando envío otro comentario
    Entonces veo que tengo que esperar
    Y conservo lo que había escrito

  Escenario: Sin conexión no pierdo lo escrito
    Dado que no tengo conexión
    Cuando envío un comentario
    Entonces veo que no se ha podido enviar
    Y conservo lo que había escrito para reintentar

  Escenario: Pulsar dos veces mientras se envía no lo duplica
    Dado que mi comentario se está enviando
    Cuando intento enviarlo otra vez
    Entonces solo queda un comentario pendiente
```

## Pantallas y estados

- Formulario: vacío, enviando, enviado, error de datos, hay que esperar, sin conexión.

## Fuera de alcance

- Guardar el nombre para la próxima vez.
