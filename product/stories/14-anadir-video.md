<!-- título: Añadir un vídeo · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero añadir un vídeo de un sitio, para que se vea en la app y desde su panel.

## Contexto

Pido lo mismo que la administración actual salvo el código QR, que puede faltar si el sitio aún no tiene panel (ver supuestos en `product.md`).

## Criterios de aceptación

```gherkin
# language: es
Característica: Añadir un vídeo
  Como persona que administra,
  quiero añadir un vídeo de un sitio,
  para que se vea en la app y desde su panel.

  Antecedentes:
    Dado que soy quien administra

  Escenario: Añado un vídeo completo
    Cuando añado "Palomar" con descripción, imagen, vídeo, latitud, longitud, enlace de descarga, código QR y entrada del blog
    Entonces cualquiera puede ver "Palomar"
    Y su código QR lleva a su entrada del blog

  Escenario: Añado un vídeo de un sitio sin panel
    Cuando añado "Palomar" con todos sus datos menos el código QR
    Entonces cualquiera puede ver "Palomar"

  Esquema del escenario: No se añade si falta un dato
    Cuando intento añadir un vídeo sin <dato>
    Entonces veo que falta <dato>
    Y no se añade

    Ejemplos:
      | dato               |
      | título             |
      | descripción        |
      | imagen             |
      | vídeo              |
      | latitud            |
      | longitud           |
      | enlace de descarga |
      | entrada del blog   |

  Esquema del escenario: La posición tiene que existir en el mapa
    Cuando intento añadir un vídeo con <posición>
    Entonces <resultado>

    Ejemplos:
      | posición      | resultado                  |
      | latitud 90    | se añade                   |
      | latitud 90,1  | veo que la latitud no vale |
      | longitud -180 | se añade                   |
      | longitud -180,1 | veo que la longitud no vale |

  Escenario: Una dirección que no es web se rechaza
    Cuando intento añadir un vídeo cuya entrada del blog es "javascript:alert(1)"
    Entonces veo que esa dirección no vale

  Escenario: No puedo repetir el código de otro vídeo
    Dado que "Lavadero" usa el código "codigo-lavadero"
    Cuando intento añadir un vídeo con el código "codigo-lavadero"
    Entonces veo que ese código ya lo usa otro vídeo
    Y no se añade

  Esquema del escenario: Sin administrar no se puede añadir
    Dado que <quién soy>
    Cuando intento añadir un vídeo
    Entonces <respuesta>
    Y no se añade

    Ejemplos:
      | quién soy                               | respuesta                  |
      | no he entrado                           | veo que tengo que entrar   |
      | he entrado sin el rol de administración | veo que no tengo permiso   |
```

## Pantallas y estados

- Lista de vídeos: vacía, cargando, error.
- Formulario de vídeo: datos incorrectos, guardando, error, sin permiso.

## Fuera de alcance

- Subir ficheros de vídeo o de imagen: escribo sus direcciones.
