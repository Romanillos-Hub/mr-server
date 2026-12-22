<!-- título: Ver los vídeos sin cuenta · actividad: Conocer el pueblo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero ver los vídeos del pueblo y sus enlaces, para conocer sus sitios sin trámites.

## Contexto

Cada vídeo tiene título, descripción, imagen, vídeo, posición en el mapa, enlace de descarga, entrada del blog y, a veces, enlaces propios. Las descripciones son texto con saltos de línea.

## Criterios de aceptación

```gherkin
# language: es
Característica: Ver los vídeos sin cuenta
  Como persona anónima,
  quiero ver los vídeos del pueblo y sus enlaces,
  para conocer sus sitios sin trámites.

  Escenario: Veo la lista de vídeos sin haber entrado
    Dado que existen los vídeos "Lavadero" y "Fuente vieja"
    Cuando pido los vídeos
    Entonces veo "Lavadero" y "Fuente vieja"

  Escenario: Veo un vídeo con sus enlaces
    Dado que "Monumento al pastor" tiene el enlace "Romance de la loba parda"
    Cuando abro "Monumento al pastor"
    Entonces veo su título, descripción, imagen, vídeo, posición, enlace de descarga y entrada del blog
    Y veo el enlace "Romance de la loba parda"

  Escenario: Sin vídeos, la lista está vacía
    Dado que no hay ningún vídeo
    Cuando pido los vídeos
    Entonces recibo una lista vacía

  Escenario: Un vídeo que no existe se dice que no existe
    Cuando abro un vídeo que no existe
    Entonces veo que no existe

  Escenario: Con sesión y sin administrar veo lo mismo
    Dado que he entrado sin el rol de administración
    Cuando pido los vídeos
    Entonces veo lo mismo que una persona anónima
```

## Pantallas y estados

- Ver la historia de la app (06).

## Fuera de alcance

- Los comentarios de cada vídeo (historia 09).
- Buscar o filtrar vídeos.
