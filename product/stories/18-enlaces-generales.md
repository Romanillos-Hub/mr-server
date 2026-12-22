<!-- título: Gestionar los enlaces generales · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero añadir, editar y borrar los enlaces generales, para tener la información del pueblo al día.

## Contexto

Corrige el fallo por el que la descripción de un enlace no se guardaba.

## Criterios de aceptación

```gherkin
# language: es
Característica: Gestionar los enlaces generales
  Como persona que administra,
  quiero añadir, editar y borrar los enlaces generales,
  para tener la información del pueblo al día.

  Escenario: Añado un enlace y se ve
    Dado que soy quien administra
    Cuando añado "Peña cultural" con tipo, icono, dirección y descripción
    Entonces cualquiera lo ve entre los enlaces, con su descripción

  Escenario: Edito un enlace
    Dado que soy quien administra y existe "Breve Historia"
    Cuando cambio su descripción
    Entonces se ve la descripción nueva

  Escenario: Borro un enlace tras confirmarlo
    Dado que soy quien administra y existe "Breve Historia"
    Cuando lo borro y confirmo
    Entonces deja de verse

  Esquema del escenario: No se guarda con datos que no valen
    Dado que soy quien administra
    Cuando intento guardar un enlace <problema>
    Entonces veo qué dato tengo que corregir

    Ejemplos:
      | problema                        |
      | sin tipo                        |
      | sin nombre                      |
      | sin icono                       |
      | sin dirección                   |
      | cuya dirección no es una web    |

  Escenario: No puedo cambiar un enlace que ya se borró
    Dado que soy quien administra y "Breve Historia" se ha borrado
    Cuando intento guardar un cambio en él
    Entonces veo que ya no existe

  Esquema del escenario: Sin administrar no se cambian los enlaces
    Dado que <quién soy>
    Cuando intento <acción> un enlace general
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

- Lista y formulario de enlaces: vacío, cargando, datos incorrectos, error, sin permiso, confirmación de borrado.

## Fuera de alcance

- Ordenarlos a mano.
