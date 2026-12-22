<!-- título: Frenar los comentarios abusivos · actividad: Compartir un recuerdo · etiquetas: story, needs-decision · hito: MVP -->
## Historia

Como persona que administra, quiero limitar lo que se puede enviar, para que el spam no llene la lista de pendientes.

## Contexto

Acordado: límites de longitud, un límite por dirección de conexión más estricto para escribir que para leer, solo texto y sin captcha. Los números de abajo son una propuesta.

## Criterios de aceptación

```gherkin
# language: es
Característica: Frenar los comentarios abusivos
  Como persona que administra,
  quiero limitar lo que se puede enviar,
  para que el spam no llene la lista de pendientes.

  Antecedentes:
    Dado que existe el vídeo "Lavadero"

  Regla: El nombre y el texto tienen una longitud máxima

    Esquema del escenario: Límites de longitud
      Cuando una persona anónima envía un comentario con <dato> de <letras> caracteres
      Entonces el comentario <resultado>

      Ejemplos:
        | dato      | letras | resultado      |
        | un nombre | 50     | queda pendiente |
        | un nombre | 51     | se rechaza     |
        | un texto  | 1000   | queda pendiente |
        | un texto  | 1001   | se rechaza     |

    Escenario: Solo espacios no cuenta como texto
      Cuando una persona anónima envía un comentario cuyo texto son solo espacios
      Entonces ve que falta el texto

  Regla: Hay un máximo de envíos seguidos desde la misma conexión

    Escenario: El sexto envío en un minuto se rechaza
      Dado que desde mi conexión he enviado 5 comentarios en el último minuto
      Cuando envío otro
      Entonces veo que tengo que esperar antes de enviar más
      Y no se guarda

    Escenario: Pasado el tiempo puedo volver a enviar
      Dado que me han pedido esperar y ha pasado un minuto
      Cuando envío un comentario
      Entonces queda pendiente

    Escenario: Llegar al límite no me impide leer
      Dado que me han pedido esperar
      Cuando abro los comentarios de "Lavadero"
      Entonces los veo

  Regla: Un comentario es solo texto

    Escenario: El código que alguien escriba se ve como texto
      Dado que se ha publicado un comentario con el texto "<b>hola</b> <script>alert(1)</script>"
      Cuando se muestran los comentarios de "Lavadero"
      Entonces se ve ese texto tal cual
      Y no se ejecuta ni cambia el formato
```

## Pantallas y estados

- Formulario de la app: demasiado largo, hay que esperar.

## Fuera de alcance

- Captcha y filtros de palabras.

## Preguntas abiertas

- ¿Valen 50 caracteres de nombre, 1000 de texto y 5 envíos por minuto por conexión? En el pueblo varias personas pueden compartir conexión.
