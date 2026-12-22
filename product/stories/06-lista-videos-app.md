<!-- título: Ver la lista de vídeos en la app · actividad: Conocer el pueblo · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero ver en la app los vídeos del pueblo, para elegir cuál ver.

## Contexto

Hoy la app muestra como mucho 30 y, si la carga falla, se queda cargando. La página de cada vídeo (reproductor, descripción y mapa) ya existe y se mantiene.

## Criterios de aceptación

```gherkin
# language: es
Característica: Ver la lista de vídeos en la app
  Como persona anónima,
  quiero ver en la app los vídeos del pueblo,
  para elegir cuál ver.

  Escenario: Veo los vídeos y abro uno
    Dado que existe el vídeo "Lavadero"
    Cuando abro "Lavadero" desde la lista de la app
    Entonces veo su vídeo, su título, su descripción y su posición en el mapa

  Escenario: Veo todos los vídeos aunque lleguen en varias tandas
    Dado que hay más vídeos de los que llegan en una tanda
    Cuando abro la app
    Entonces puedo llegar a todos los vídeos

  Escenario: Mientras se cargan, veo que está cargando
    Cuando abro la app y la lista aún no ha llegado
    Entonces veo que se está cargando

  Escenario: Sin vídeos, la app lo dice
    Dado que no hay ningún vídeo
    Cuando abro la app
    Entonces veo que todavía no hay vídeos

  Esquema del escenario: Si no se puede cargar, veo un error claro
    Dado que <problema>
    Cuando abro la app
    Entonces veo que no se han podido cargar los vídeos
    Y puedo intentarlo otra vez

    Ejemplos:
      | problema                        |
      | no tengo conexión               |
      | el servidor responde con error  |

  Escenario: Al reintentar con conexión, aparecen los vídeos
    Dado que la carga ha fallado y vuelvo a tener conexión
    Cuando lo intento otra vez
    Entonces veo los vídeos
```

## Pantallas y estados

- Lista de vídeos: cargando, vacía, error con reintento.
- Página de vídeo.

## Fuera de alcance

- Usar la app sin conexión.
