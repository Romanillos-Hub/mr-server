<!-- título: Borrar un vídeo · actividad: Cuidar el contenido · etiquetas: story, needs-decision · hito: MVP -->
## Historia

Como persona que administra, quiero borrar un vídeo, para que deje de verse lo que ya no quiero publicar.

## Criterios de aceptación

```gherkin
# language: es
Característica: Borrar un vídeo
  Como persona que administra,
  quiero borrar un vídeo,
  para que deje de verse lo que ya no quiero publicar.

  Antecedentes:
    Dado que existe el vídeo "Lavadero" con enlaces y comentarios

  Escenario: Borro un vídeo tras confirmarlo
    Dado que soy quien administra
    Cuando borro "Lavadero" y confirmo, sabiendo que se pierden sus enlaces y comentarios
    Entonces "Lavadero" ya no se ve
    Y sus enlaces y comentarios tampoco
    Y su QR lleva a la portada del blog

  Escenario: Si no confirmo, no se borra
    Dado que soy quien administra
    Cuando empiezo a borrar "Lavadero" y lo cancelo
    Entonces sigue como estaba

  Escenario: Borrar dos veces avisa de que ya no existe
    Dado que soy quien administra y "Lavadero" ya se ha borrado
    Cuando intento borrarlo otra vez
    Entonces veo que ya no existe

  Esquema del escenario: Sin administrar no se puede borrar
    Dado que <quién soy>
    Cuando intento borrar "Lavadero"
    Entonces <respuesta>
    Y sigue existiendo

    Ejemplos:
      | quién soy                               | respuesta                |
      | no he entrado                           | veo que tengo que entrar |
      | he entrado sin el rol de administración | veo que no tengo permiso |
```

## Pantallas y estados

- Confirmación de borrado, que nombra el vídeo y lo que se pierde.

## Fuera de alcance

- Recuperar lo borrado.

## Preguntas abiertas

- Al borrar un vídeo, ¿se borran sus comentarios? Propongo que sí.
