<!-- título: Escanear el QR de un vídeo · actividad: Llegar desde un panel · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero escanear el QR de un panel, para leer sobre el sitio que tengo delante.

## Contexto

Los paneles ya están impresos: la dirección `api.romanillos.net/siempre-abierto/video/qr/<código>` y sus códigos no cambian. Antes y justo después del cambio de servidor compruebo los ocho QR.

## Criterios de aceptación

```gherkin
# language: es
Característica: Escanear el QR de un vídeo
  Como persona anónima,
  quiero escanear el QR de un panel,
  para leer sobre el sitio que tengo delante.

  Antecedentes:
    Dado que existe el vídeo "Lavadero" con el código "codigo-lavadero" y la entrada "https://blog.romanillos.net/lavadero/"

  Escenario: Un código conocido lleva a la entrada del blog de su vídeo
    Cuando escaneo el QR con el código "codigo-lavadero"
    Entonces acabo en "https://blog.romanillos.net/lavadero/" sin tener que entrar

  Escenario: Un código desconocido lleva a la portada del blog
    Cuando escaneo un QR de vídeo con el código "no-existe"
    Entonces acabo en la portada de "https://blog.romanillos.net"

  Escenario: El QR de un vídeo borrado lleva a la portada del blog
    Dado que quien administra ha borrado "Lavadero"
    Cuando escaneo el QR con el código "codigo-lavadero"
    Entonces acabo en la portada del blog

  Escenario: Si cambia la entrada del blog, el mismo panel lleva a la nueva
    Dado que la entrada de "Lavadero" ahora es "https://blog.romanillos.net/lavadero-nuevo/"
    Cuando escaneo el QR con el código "codigo-lavadero"
    Entonces acabo en "https://blog.romanillos.net/lavadero-nuevo/"
```

## Pantallas y estados

- Ninguna propia: se llega al blog.

## Fuera de alcance

- Crear o imprimir códigos QR.
