<!-- título: Ver el QR de un vídeo · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero ver el QR de un vídeo en su página de la administración, para probarlo e imprimirlo.

## Contexto

El QR lleva a la dirección pública del vídeo, la misma que usan los paneles del pueblo (`https://api.romanillos.net/siempre-abierto/video/qr/<código>`), nunca a una de la administración. Adónde lleva al escanearlo es la historia 01. El aviso al cambiar el código es propuesta mía, no algo que se haya pedido.

## Criterios de aceptación

```gherkin
# language: es
Característica: Ver el QR de un vídeo
  Como persona que administra,
  quiero ver el QR de un vídeo en su página de la administración,
  para probarlo e imprimirlo.

  Antecedentes:
    Dado que soy quien administra
    Y existe el vídeo "Lavadero" con el código "codigo-lavadero"

  Escenario: El QR de la página lleva a la dirección pública del vídeo
    Cuando abro "Lavadero" en la administración y escaneo el QR que veo
    Entonces llego a "https://api.romanillos.net/siempre-abierto/video/qr/codigo-lavadero"
    Y no a una dirección de la administración

  Escenario: La dirección se puede leer y abrir para probarla
    Cuando abro "Lavadero" en la administración
    Entonces veo escrita la dirección pública de su QR
    Y puedo abrirla para comprobar adónde lleva

  Esquema del escenario: Descargo el QR para imprimirlo
    Cuando descargo el QR de "Lavadero" en <formato>
    Entonces obtengo un fichero <formato> con un QR que lleva a la misma dirección pública

    Ejemplos:
      | formato |
      | SVG     |
      | PNG     |

  Escenario: Un vídeo sin código no muestra QR y explica por qué
    Dado que existe el vídeo "Palomar" sin código QR
    Cuando abro "Palomar" en la administración
    Entonces no veo ningún QR ni puedo descargarlo
    Y veo que es porque el vídeo no tiene código

  # Propuesta mía, no pedida
  Escenario: Cambiar el código avisa de que los paneles impresos dejarán de valer
    Cuando cambio el código de "Lavadero"
    Entonces antes de guardar se me avisa de que los paneles impresos con el código anterior dejarán de llevar al vídeo
    Y si lo confirmo, el código anterior lleva a la portada del blog

  Esquema del escenario: Sin administrar no se llega a la página del vídeo en la administración
    Dado que <quién soy>
    Cuando intento abrir "Lavadero" en la administración
    Entonces <respuesta>

    Ejemplos:
      | quién soy                               | respuesta                |
      | no he entrado                           | veo que tengo que entrar |
      | he entrado sin el rol de administración | veo que no tengo permiso |
```

## Pantallas y estados

- Página del vídeo en la administración: con QR, sin código, cargando, error, sin permiso.
- Aviso al cambiar el código.

## Fuera de alcance

- Diseñar el panel o el cartel, y generar el QR de la app.
