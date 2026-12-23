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
