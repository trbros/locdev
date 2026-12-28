# Inicio de sesión social

Google y otros proveedores rechazan `https://tienda.test` como dirección de retorno, porque `.test` no es un dominio público. Pero aceptan `http://localhost`. LocDev recibe ahí el inicio de sesión y lo reenvía a tu sitio, así «Iniciar sesión con Google» funciona en la dirección `.test`, con HTTPS y cookies como siempre.

## Con el proveedor real

En **Sitio → Configuración → inicio de sesión social**, o en la terminal, indica la ruta de retorno que usa tu código:

```bash
locdev oauth /auth/google/callback --site tienda
```

LocDev muestra una dirección como `http://localhost/_locdev/callback/tienda/auth/google/callback`. Úsala en los **dos** lugares, porque el proveedor las compara:

1. en la consola del proveedor, como URI de redirección autorizada;
2. en el ajuste de retorno de tu app (`GOOGLE_REDIRECT_URI`, `redirectUri`…).

El navegador vuelve a `localhost` y LocDev lo reenvía a `https://tienda.test/auth/google/callback`, con todo lo que envió el proveedor. Si el proxy usa otro puerto, como el 7080, forma parte de la dirección.

## Sin ninguna cuenta

LocDev también tiene un proveedor de prueba, con tres personas inventadas para elegir, o cualquier nombre y correo. No necesita registro, claves ni internet. Configúralo en tu app como proveedor **OpenID Connect**:

| Ajuste             | Valor                                                             |
| ------------------ | ----------------------------------------------------------------- |
| Issuer             | `http://localhost/_locdev/login`                                  |
| Discovery          | `http://localhost/_locdev/login/.well-known/openid-configuration` |
| Client ID y secret | cualquiera                                                        |

Sus tokens están firmados de verdad, así que tu biblioteca los comprueba como haría con los de Google. Sirve para probar el primer inicio de sesión, un usuario que vuelve y uno que cancela.

## Conviene saber

- En producción, registra tu dominio público y deja el proveedor de prueba fuera de la configuración.
- Solo este equipo alcanza estas direcciones, y el proveedor de prueba solo devuelve personas a sitios locales. En un móvil o por un [túnel](/docs/tunnels), usa la dirección pública.
- Un proveedor que solo acepta retornos HTTPS no aceptará esta.
- Probado con una biblioteca oficial de OpenID Connect y el navegador, no con una cuenta de Google.
