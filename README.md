# Spotifast Glow

Un cliente de Spotify para Windows, ligero y con otro diseño. Es una versión modificada de
[Spotifast](https://github.com/crmne/spotifast), de Carmine Paolino, hecha en Rust y sin navegador dentro.

[![Video de Spotifast Glow](docs/glow/demo.webp)](docs/glow/demo.mp4)

**[Ver el video en Full HD](docs/glow/demo.mp4)** (30 segundos, sin sonido)

![Pantalla de inicio](docs/glow/inicio.png)

![Letras a pantalla completa](docs/glow/letras.png)

*Las capturas usan datos de ejemplo. En el video, la página de Bryartz es la app real sonando; el inicio y la letra
son de ejemplo.*

- **Gasta poco:** 134 MB de RAM con música sonando, frente a 655–813 MB de Spotify oficial en el mismo PC
  (medición corta, del 30 de diciembre de 2026; en el tuyo puede variar).
- **El color de la portada** ilumina toda la ventana.
- **Letras a pantalla completa**, palabra por palabra cuando la canción trae esos tiempos.

> [!IMPORTANT]
> Necesitas **Spotify Premium** para escuchar música. Este proyecto no es de Spotify ni tiene relación con
> Spotify, y tampoco es una versión oficial de Spotifast.

## Instalar

1. Descarga
   **[spotifast-glow-instalador.exe](https://github.com/bntkpp/spotifast-glow/releases/latest/download/spotifast-glow-instalador.exe)**.
2. Ábrelo y pulsa **Siguiente**. No pide permisos de administrador.
3. Se crea un acceso directo en el escritorio y en el menú Inicio.

Necesitas Windows 10 u 11 de 64 bits. Windows puede mostrar **"Windows protegió su PC"** porque el programa no está
firmado con un certificado de pago. Si confías en quien te lo pasó, pulsa **Más información → Ejecutar de todas
formas**. Si no, puedes [compilarlo tú](#compilarlo-tú).

¿Prefieres no instalar nada? En [Releases](https://github.com/bntkpp/spotifast-glow/releases/latest) también hay un zip:
extráelo y abre `spotifast.exe`.

**Para desinstalarla:** Configuración de Windows → Aplicaciones → Spotifast Glow. Tu sesión y tus ajustes se quedan
guardados en `%APPDATA%\paolino\spotifast` y `%LOCALAPPDATA%\paolino\spotifast`, que comparte con Spotifast oficial.

## Primer uso (unos 5 minutos)

Solo se hace una vez.

### 1. Consigue tu Client ID

Spotify pide que cada persona registre la app en su propia cuenta. Es gratis y no hay que programar.

1. Entra en el [panel de desarrolladores de Spotify](https://developer.spotify.com/dashboard) con tu cuenta Premium.
2. Pulsa **Create app**. Pon el nombre y la descripción que quieras.
3. En **Redirect URIs**, añade exactamente esta dirección:

   ```text
   http://127.0.0.1:8989/login
   ```

4. Marca **Web API**, acepta los términos y guarda.
5. Copia el **Client ID**.

El **Client Secret** no se usa: no lo pegues en ningún sitio ni se lo pases a nadie.

### 2. Conecta tu cuenta

Pega el Client ID en la app, pulsa **Iniciar sesión con Spotify** y acepta en el navegador. La app nunca ve tu
contraseña.

### 3. Activa el sonido con Soloist

Soloist es el reproductor de la propia Spotify. La app lo descarga y lo mantiene al día.

1. Pulsa **Configurar Soloist**.
2. Copia tu clave desde la [página de Soloist](https://developer.spotify.com/dashboard/soloist) y pégala en la app.
   Es personal: no la compartas.
3. Abre Spotify en el móvil o en el PC y elige una vez el dispositivo que te indica la app.

Después puedes cerrar Spotify oficial.

## Uso diario

| Quiero… | Cómo |
|---|---|
| Ver las letras a pantalla completa | Micrófono de la barra de abajo, o `F`. Mueve el ratón para ver los controles |
| Salir de las letras | `Esc` |
| Ver las letras en un panel lateral | `L` |
| Pausar o seguir | `Espacio` |
| Buscar | `Ctrl+F` o `/` |
| Abrir la cola | `Q` |
| Mostrar u ocultar la biblioteca | `Ctrl+B` o el icono de los libros |
| Silenciar | `M` |
| Ver todos los atajos | `Ctrl+/` |
| Cerrar del todo | `Ctrl+Q`. La **X** solo la esconde junto al reloj y la música sigue |

## Si algo falla

| Problema | Solución |
|---|---|
| **Invalid redirect URI** al iniciar sesión | La dirección del paso 1 no es idéntica. Cópiala otra vez y guarda |
| Las canciones cargan pero no suenan | Usa Soloist, no el reproductor integrado: Spotify lo bloquea en algunas cuentas. Está en Ajustes |
| Spotify no reconoce el Client ID | Cópialo de nuevo y entra con la misma cuenta que lo creó |
| La app "no se cierra" | Sigue junto al reloj. Usa `Ctrl+Q` |

Para lo demás sirve la [guía de Spotifast](https://spotifast.rocks/troubleshooting/), en inglés. Si el problema es de esta
versión, abre un [issue aquí](https://github.com/bntkpp/spotifast-glow/issues) y no en el proyecto original.

## Actualizaciones

Esta versión **no se actualiza sola**. Las nuevas aparecerán en
[Releases](https://github.com/bntkpp/spotifast-glow/releases): descarga el instalador nuevo y ábrelo. Él mismo cierra la app y la reemplaza.
Tu sesión y tus ajustes se conservan.

No actives la búsqueda de actualizaciones en Ajustes: instalaría Spotifast oficial encima y perderías este diseño.
Las dos versiones comparten sesión y ajustes si las usas en el mismo PC.

## Compilarlo tú

Necesitas [Rust](https://rustup.rs) y Visual Studio Build Tools con **Desarrollo para el escritorio con C++**.

```powershell
git clone -c core.longpaths=true https://github.com/bntkpp/spotifast-glow.git
```

```powershell
cd spotifast-glow
```

```powershell
cargo build --release --locked --no-default-features --features soloist-native-audio
```

El programa queda en `target\release\spotifast.exe`. Se compila sin MilkDrop para no necesitar más herramientas.

## Créditos y licencia

- Basado en [Spotifast](https://github.com/crmne/spotifast) 0.19.0, © 2026 Carmine Paolino. Su README está en
  [README.spotifast.md](README.spotifast.md).
- El aspecto se inspira en el video de demostración de Rustifly. No usa su código ni su logo.
- Licencia [MIT](LICENSE).
