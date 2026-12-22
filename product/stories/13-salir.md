<!-- título: Salir de la administración · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero cerrar mi sesión, para que nadie cambie nada desde mi dispositivo.

## Criterios de aceptación

```gherkin
# language: es
Característica: Salir de la administración
  Como persona que administra,
  quiero cerrar mi sesión,
  para que nadie cambie nada desde mi dispositivo.

  Antecedentes:
    Dado que he entrado como quien administra

  Escenario: Al salir se vuelve a pedir la entrada
    Cuando salgo
    Entonces abrir una página de la administración me pide entrar

  Escenario: Después de salir no veo comentarios pendientes
    Dado que hay un comentario pendiente
    Cuando salgo
    Entonces no puedo verlo

  Escenario: Volver atrás no me devuelve la sesión
    Cuando salgo y vuelvo a la página anterior
    Entonces se me pide entrar
```

## Pantallas y estados

- Menú de la cuenta, entrada.

## Fuera de alcance

- Cerrar la sesión en otros dispositivos.
