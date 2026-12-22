<!-- título: Editar un vídeo · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero editar un vídeo, para corregirlo o ponerlo al día.

## Criterios de aceptación

```gherkin
# language: es
Característica: Editar un vídeo
  Como persona que administra,
  quiero editar un vídeo,
  para corregirlo o ponerlo al día.

  Antecedentes:
    Dado que existe el vídeo "Lavadero" con un enlace propio y el código "codigo-lavadero"

  Escenario: Cambio un dato y el resto se conserva
    Dado que soy quien administra
    Cuando cambio la descripción de "Lavadero"
    Entonces se ve la descripción nueva
    Y conserva sus demás datos, sus enlaces y sus comentarios

  Escenario: No puedo dejar vacío un dato obligatorio
    Dado que soy quien administra
    Cuando intento dejar "Lavadero" sin título
    Entonces veo que falta el título
    Y sigue como estaba

  Escenario: No puedo ponerle el código de otro vídeo
    Dado que soy quien administra y "Fuente vieja" usa el código "codigo-fuente"
    Cuando intento poner "codigo-fuente" a "Lavadero"
    Entonces veo que ese código ya lo usa otro vídeo

  Escenario: No puedo editar un vídeo que ya se borró
    Dado que soy quien administra y "Lavadero" se ha borrado
    Cuando intento guardar un cambio en "Lavadero"
    Entonces veo que ya no existe
    Y no vuelve a aparecer

  Esquema del escenario: Sin administrar no se puede editar
    Dado que <quién soy>
    Cuando intento cambiar el título de "Lavadero"
    Entonces <respuesta>
    Y sigue como estaba

    Ejemplos:
      | quién soy                               | respuesta                |
      | no he entrado                           | veo que tengo que entrar |
      | he entrado sin el rol de administración | veo que no tengo permiso |
```

## Pantallas y estados

- Formulario de vídeo: cargando, datos incorrectos, ya no existe.

## Fuera de alcance

- Historial de cambios.
- El aviso al cambiar el código QR (historia 22).
