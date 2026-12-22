# language: es
Característica: Ver los enlaces sin cuenta
  Como persona anónima,
  quiero ver los enlaces generales del pueblo,
  para llegar a más información.

  Escenario: Veo los enlaces generales sin haber entrado
    Dado que existen los enlaces generales "Blog Mi Romanillos" y "Breve Historia"
    Cuando pido los enlaces
    Entonces veo de cada uno su tipo, nombre, icono, dirección y descripción

  Escenario: Los enlaces de un vídeo no salen entre los generales
    Dado que "Monumento al pastor" tiene el enlace "Romance de la loba parda"
    Cuando pido los enlaces
    Entonces "Romance de la loba parda" no está

  Escenario: Sin enlaces, la lista está vacía
    Dado que no hay enlaces generales
    Cuando pido los enlaces
    Entonces recibo una lista vacía

  Escenario: Un enlace que no existe se dice que no existe
    Cuando abro un enlace que no existe
    Entonces veo que no existe
