<!-- título: Escanear el QR de la app · actividad: Llegar desde un panel · etiquetas: story · hito: MVP -->
## Historia

Como persona anónima, quiero escanear el QR de la app, para instalarla.

## Contexto

La dirección es `/siempre-abierto/app/qr/47244846-5012-4e30-9fd7-e700b5c20df5` y lleva a la ficha de Google Play (`com.romanillos.pack`). Esa ficha responde "no encontrada" mientras la app no esté publicada. Se conserva también `/.well-known/assetlinks.json`, con el que Android reconoce la app.

## Criterios de aceptación

```gherkin
# language: es
Característica: Escanear el QR de la app
  Como persona anónima,
  quiero escanear el QR de la app,
  para instalarla.

  Escenario: El QR de la app lleva a su ficha en Google Play
    Cuando escaneo el QR de la app
    Entonces acabo en la ficha de la app en Google Play

  Escenario: Otro código de app no existe
    Cuando abro la dirección del QR de la app con un código distinto
    Entonces veo que no existe

  Escenario: Android sigue encontrando los datos con los que reconoce la app
    Cuando se pide la declaración de la app para Android en su dirección de siempre
    Entonces llega la misma declaración que hoy
```

## Pantallas y estados

- Ninguna propia.

## Fuera de alcance

- Publicar la app en Google Play.
