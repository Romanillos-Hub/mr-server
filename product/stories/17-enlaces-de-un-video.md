<!-- título: Gestionar los enlaces de un vídeo · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero añadir, editar y borrar los enlaces de un vídeo, para completar lo que cuenta.

## Contexto

Corrige dos fallos de la administración actual: la descripción no se guardaba y un enlace con guion en la dirección no se podía editar.

## Criterios de aceptación

```gherkin
# language: es
Característica: Gestionar los enlaces de un vídeo
  Como persona que administra,
  quiero añadir, editar y borrar los enlaces de un vídeo,
  para completar lo que cuenta.

  Antecedentes:
    Dado que existe el vídeo "Monumento al pastor"

  Escenario: Añado un enlace con descripción
    Dado que soy quien administra
    Cuando le añado el enlace "Romance" con tipo, icono, dirección y descripción
    Entonces se ve en ese vídeo con su descripción

  Escenario: Edito un enlace cuya dirección lleva guiones
    Dado que soy quien administra y tiene el enlace "Romance" en "https://ejemplo.org/la-loba-parda"
    Cuando le cambio el nombre
    Entonces se ve el nombre nuevo y solo cambia ese enlace

  Escenario: Borro un enlace
    Dado que soy quien administra y tiene los enlaces "Romance" y "Canciones"
    Cuando borro "Romance" y confirmo
    Entonces solo queda "Canciones"

  Esquema del escenario: No se guarda si falta un dato
    Dado que soy quien administra
    Cuando intento añadir un enlace sin <dato>
    Entonces veo que falta <dato>

    Ejemplos:
      | dato      |
      | tipo      |
      | nombre    |
      | icono     |
      | dirección |

  Escenario: Una dirección que no es web se rechaza
    Dado que soy quien administra
    Cuando intento añadir un enlace a "javascript:alert(1)"
    Entonces veo que esa dirección no vale

  Escenario: No se repite la misma dirección en un vídeo
    Dado que soy quien administra y ya tiene un enlace a "https://ejemplo.org/romance"
    Cuando intento añadir otro a la misma dirección
    Entonces veo que ese enlace ya está

  Esquema del escenario: Sin administrar no se cambian los enlaces
    Dado que <quién soy>
    Cuando intento <acción> un enlace del vídeo
    Entonces se rechaza
    Y los enlaces siguen como estaban

    Ejemplos:
      | quién soy                               | acción |
      | no he entrado                           | añadir |
      | no he entrado                           | editar |
      | no he entrado                           | borrar |
      | he entrado sin el rol de administración | añadir |
      | he entrado sin el rol de administración | editar |
      | he entrado sin el rol de administración | borrar |
```

## Pantallas y estados

- Enlaces de un vídeo: vacío, cargando, datos incorrectos, error, sin permiso, confirmación de borrado.

## Fuera de alcance

- Ordenarlos a mano o mostrarlos en la app.
