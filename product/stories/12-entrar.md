<!-- título: Entrar en la administración · actividad: Cuidar el contenido · etiquetas: story · hito: MVP -->
## Historia

Como persona que administra, quiero entrar con mi cuenta, para que solo yo pueda cambiar lo publicado.

## Contexto

Hay una única cuenta de administración, creada al arrancar por primera vez.

## Criterios de aceptación

```gherkin
# language: es
Característica: Entrar en la administración
  Como persona que administra,
  quiero entrar con mi cuenta,
  para que solo yo pueda cambiar lo publicado.

  Escenario: Entro con mis datos
    Cuando entro con el correo y la contraseña de administración
    Entonces veo la administración de vídeos, enlaces y comentarios

  Esquema del escenario: Con datos equivocados no entro
    Cuando intento entrar con <datos>
    Entonces veo que el correo o la contraseña no son correctos
    Y no se me dice cuál de los dos falla

    Ejemplos:
      | datos                       |
      | una contraseña equivocada   |
      | un correo sin cuenta        |

  Escenario: Demasiados intentos fallidos me obligan a esperar
    Dado que he fallado muchas veces seguidas
    Cuando vuelvo a intentarlo
    Entonces veo que tengo que esperar

  Escenario: Sin entrar no veo la administración
    Cuando abro una página de la administración sin haber entrado
    Entonces se me pide entrar

  Escenario: Con una cuenta que no administra no veo la administración
    Dado que he entrado sin el rol de administración
    Cuando abro una página de la administración
    Entonces veo que no tengo permiso

  Escenario: Nadie puede crearse una cuenta
    Cuando busco cómo registrarme
    Entonces no hay forma de crear una cuenta
```

## Pantallas y estados

- Entrada: vacía, entrando, datos incorrectos, hay que esperar, error.
- Sin permiso.

## Fuera de alcance

- Recuperar o cambiar la contraseña, y más cuentas.
