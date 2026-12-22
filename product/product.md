# Mi Romanillos

Los vídeos y enlaces sobre los sitios de Romanillos de Medinaceli, para quien pasea por el pueblo o lo quiere conocer desde lejos.

## Problema

Los paneles con QR del pueblo llevan a vídeos sobre sus sitios, y detrás hay tres piezas viejas (la API, la administración y un servicio de comentarios que ya no responde). Cambiar un vídeo es frágil, hoy cualquiera puede crear, editar o borrar vídeos y enlaces en la API, y no se puede comentar. Los paneles ya están puestos: sus direcciones tienen que seguir funcionando.

## Quién lo tiene

- **Quien pasea por el pueblo**: escanea un panel y quiere ver ese sitio, sin crear una cuenta.
- **Quien lo mira desde lejos**: ve los vídeos en la app y quiere dejar un recuerdo o un comentario.
- **Quien administra**: una sola cuenta, que mantiene vídeos y enlaces y revisa los comentarios.

## Cómo lo resuelven hoy

Una API y una administración separadas. El servicio de comentarios no responde y la app no los muestra ni los envía. Los dos arreglos pendientes en la administración: las descripciones de los enlaces no se guardan y los enlaces de vídeo con un guion en la dirección no se pueden editar.

## Trabajos

1. Cuando veo un panel en el pueblo, quiero escanear su QR, para saber qué es ese sitio.
2. Cuando quiero conocer Romanillos, quiero ver sus vídeos y enlaces sin cuenta, para hacerlo sin trámites.
3. Cuando un vídeo me trae un recuerdo, quiero comentarlo sin cuenta, para compartirlo.
4. Cuando cambia algo de un sitio, quiero actualizar su vídeo y sus enlaces, para que lo publicado esté al día.
5. Cuando llega un comentario, quiero revisarlo antes de que se vea, para que no se publique spam ni nada ofensivo.

## Fuera de alcance

- Cuentas para comentar, registro abierto o más de una cuenta de administración.
- Editar comentarios, o crearlos desde la administración: publico, retiro o borro.
- Recuperar los comentarios antiguos: empiezo de cero.
- Captcha, por ahora.
- Las direcciones `/links` y `/videos`: hoy no existen y no las añado.
- Una web pública con los vídeos: la hacen la app y el blog.

## Restricciones

- Los códigos de los paneles impresos no cambian. Las direcciones que funcionan hoy en `api.romanillos.net` siguen funcionando, con los identificadores antiguos.
- El nombre y el texto de un comentario son datos personales: la página de privacidad del blog tiene que mencionarlos antes de publicar la app.
- El repositorio es público: nada de datos personales en las historias ni en los ejemplos.

## Señales de que funciona

- Los ocho QR de vídeo y el de la app responden igual antes y después del cambio.
- Actualizo un vídeo desde la administración y la app lo muestra sin tocar código.
- Alguien comenta desde la app y el comentario solo aparece cuando lo publico.
- El servicio antiguo se apaga sin que nadie note el cambio en los paneles.

## Supuestos

No los he podido confirmar; si alguno es falso, cambian las historias que se indican.

- La app no está publicada, así que no hay instalaciones antiguas que dependan del formato de datos anterior (direcciones antiguas).
- Los campos obligatorios de un vídeo son los que pide la administración actual: título, descripción, imagen, vídeo, latitud, longitud, enlace de descarga y entrada del blog. El código QR, que hoy también se pide, pasa a ser opcional para que pueda haber vídeos sin panel. Los ocho vídeos publicados el 2026-12-22 lo tienen todo (uno con un enlace de descarga de prueba).
- En un enlace, el tipo, el nombre, el icono y la dirección son obligatorios y la descripción es opcional (hoy todas están vacías).
- Las direcciones que escribo tienen que ser direcciones web (`http` o `https`). No compruebo que el vídeo sea de YouTube, aunque la app actual solo reproduce YouTube.
- Un código QR no puede repetirse entre vídeos, y un vídeo no tiene dos enlaces con la misma dirección.
- Por las direcciones antiguas solo se lee; no se puede crear, cambiar ni borrar.
- El HTML que alguien escriba en un comentario se muestra como texto, no se rechaza.
- Tampoco quien administra puede enviar un comentario ya publicado.
- Dos envíos iguales son dos comentarios pendientes.
- Los comentarios se listan del más antiguo al más reciente, y los vídeos y enlaces en el orden en que se añadieron.
- La cuenta de administración no se crea ni recupera desde la pantalla de entrada, y entrar tiene un límite de intentos (lo que trae la plantilla).

## Registro de decisiones

| fecha | decisión | por qué |
|---|---|---|
| 2026-12-22 | Un solo servidor sustituye la API, la administración y el servicio de comentarios | menos piezas que mantener |
| 2026-12-22 | Cualquiera envía comentarios sin cuenta; siempre quedan pendientes y solo administración los publica | participar sin trámites sin publicar a ciegas |
| 2026-12-22 | Sin rol de administración, un comentario pendiente no existe | nadie puede saber que está esperando |
| 2026-12-22 | Los QR y las direcciones antiguas se conservan; `/links` y `/videos` no se añaden | los paneles ya están puestos |
| 2026-12-22 | Los comentarios empiezan vacíos | no hay copia de los antiguos |
| 2026-12-22 | El QR de cada vídeo se ve y se descarga (SVG y PNG) desde su página en la administración | poder probarlo e imprimirlo |
| 2026-12-22 | Todas las historias entran en el MVP | el cambio sustituye de una vez lo que hay |
