<!-- título: Usar las direcciones antiguas · actividad: Llegar desde un panel · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero que las direcciones que ya tenía sigan funcionando, para no perder lo que guardé.

## Contexto

`/link`, `/video`, `/link/<id>` y `/video/<id o código QR>` responden datos hoy, así que redirigen al mismo elemento en la API nueva, con los identificadores antiguos. Los datos llegan en el formato nuevo. `/links` y `/videos` hoy no existen y no se añaden.

## Criterios de aceptación

```gherkin
# language: es
Característica: Usar las direcciones antiguas
  Como persona anónima,
  quiero que las direcciones que ya tenía sigan funcionando,
  para no perder lo que guardé.

  Antecedentes:
    Dado que existe el vídeo "Lavadero" con el identificador antiguo "video-antiguo" y el código "codigo-lavadero"
    Y existe el enlace general "Blog Mi Romanillos" con el identificador antiguo "enlace-antiguo"

  Esquema del escenario: Cada dirección antigua lleva a lo mismo de antes
    Cuando pido la dirección antigua "<dirección>"
    Entonces se me redirige y recibo <contenido>

    Ejemplos:
      | dirección              | contenido                         |
      | /video                 | la lista de vídeos                |
      | /link                  | la lista de enlaces generales     |
      | /video/video-antiguo   | el vídeo "Lavadero"               |
      | /video/codigo-lavadero | el vídeo "Lavadero"               |
      | /link/enlace-antiguo   | el enlace "Blog Mi Romanillos"    |

  Esquema del escenario: Un elemento que no existe se dice que no existe
    Cuando pido la dirección antigua "<dirección>"
    Entonces acabo viendo que no existe

    Ejemplos:
      | dirección       |
      | /video/no-existe |
      | /link/no-existe  |

  Esquema del escenario: Las direcciones en plural siguen sin existir
    Cuando pido "<dirección>"
    Entonces veo que no existe

    Ejemplos:
      | dirección |
      | /links    |
      | /videos   |

  Escenario: Por las direcciones antiguas no se puede cambiar nada
    Cuando intento borrar "Lavadero" por su dirección antigua sin haber entrado
    Entonces se rechaza
    Y "Lavadero" sigue existiendo
```

## Pantallas y estados

- Ninguna.

## Fuera de alcance

- Devolver los datos con el formato antiguo.
