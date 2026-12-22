<!-- título: Leer los comentarios publicados · actividad: Compartir un recuerdo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero leer los comentarios publicados de un vídeo, para saber qué recuerdan otras personas.

## Contexto

Sin el rol de administración, un comentario pendiente es como si no existiera, en la lista y pidiéndolo suelto.

## Criterios de aceptación

```gherkin
# language: es
Característica: Leer los comentarios publicados
  Como persona anónima,
  quiero leer los comentarios publicados de un vídeo,
  para saber qué recuerdan otras personas.

  Antecedentes:
    Dado que "Lavadero" tiene un comentario publicado de "Ada" y otro pendiente de "Noa"

  Esquema del escenario: Sin administrar solo veo los publicados
    Dado que <quién soy>
    Cuando abro los comentarios de "Lavadero"
    Entonces veo el de "Ada"
    Y no veo el de "Noa" ni nada que indique que existe

    Ejemplos:
      | quién soy                                   |
      | no he entrado                               |
      | he entrado sin el rol de administración     |

  Esquema del escenario: Pedir suelto un comentario pendiente es como pedir uno que no existe
    Dado que <quién soy>
    Cuando pido directamente el comentario de "Noa"
    Entonces veo que no existe

    Ejemplos:
      | quién soy                                   |
      | no he entrado                               |
      | he entrado sin el rol de administración     |

  Escenario: Quien administra ve los dos con su estado
    Dado que soy quien administra
    Cuando abro los comentarios de "Lavadero"
    Entonces veo el de "Ada" como publicado y el de "Noa" como pendiente

  Escenario: Después de que lo lea quien administra, sigue oculto para el resto
    Dado que quien administra acaba de abrir el comentario de "Noa"
    Cuando una persona anónima pide ese comentario
    Entonces ve que no existe

  Escenario: Un vídeo sin comentarios publicados tiene la lista vacía
    Dado que "Fuente vieja" no tiene comentarios publicados
    Cuando abro los comentarios de "Fuente vieja"
    Entonces recibo una lista vacía
```

## Pantallas y estados

- Ver historia 10.

## Fuera de alcance

- Contar o avisar de comentarios pendientes a quien no administra.
