<!-- título: Enviar un comentario sin cuenta · actividad: Compartir un recuerdo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero enviar un comentario sobre un vídeo sin crear una cuenta, para compartir lo que recuerdo.

## Contexto

Un comentario tiene nombre, texto y vídeo. Siempre queda pendiente hasta que quien administra lo publica. Los límites están en la historia 08.

## Criterios de aceptación

```gherkin
# language: es
Característica: Enviar un comentario sin cuenta
  Como persona anónima,
  quiero enviar un comentario sobre un vídeo sin crear una cuenta,
  para compartir lo que recuerdo.

  Antecedentes:
    Dado que existe el vídeo "Lavadero"

  Escenario: Mi comentario queda pendiente
    Cuando envío en "Lavadero" el comentario "Aquí lavaba mi abuela" con el nombre "Ada"
    Entonces veo que se publicará cuando se revise
    Y todavía no aparece entre los comentarios de "Lavadero"

  Escenario: No puedo enviar un comentario ya publicado
    Cuando intento enviar en "Lavadero" un comentario marcado como publicado
    Entonces se rechaza porque no tengo permiso
    Y no se guarda nada

  Escenario: Tampoco quien administra puede enviarlo ya publicado
    Dado que soy quien administra
    Cuando intento enviar en "Lavadero" un comentario marcado como publicado
    Entonces se rechaza
    Y no se guarda nada

  Esquema del escenario: Faltan datos obligatorios
    Cuando intento enviar un comentario sin <dato>
    Entonces veo que falta <dato>
    Y no se guarda nada

    Ejemplos:
      | dato   |
      | nombre |
      | texto  |
      | vídeo  |

  Escenario: No puedo comentar un vídeo que no existe
    Cuando intento enviar un comentario en un vídeo que no existe
    Entonces veo que ese vídeo no existe
    Y no se guarda nada

  Escenario: Si lo envío dos veces, quedan dos pendientes
    Cuando envío dos veces el mismo comentario en "Lavadero"
    Entonces hay dos comentarios pendientes para revisar
```

## Pantallas y estados

- Formulario de la app (historia 11).

## Fuera de alcance

- Responder a un comentario, editarlo o saber si ya se ha publicado.
