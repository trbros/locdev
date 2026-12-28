# LocDev no celular

O app LocDev para Android e iOS conversa com este computador pela sua rede local: veja quais projetos estão no ar, inicie e pare, leia logs e e-mails capturados e, se você permitir, edite código, rode comandos e atualize pacotes. Nada passa por um servidor nosso.

## Parear

1. Coloque o computador e o celular na mesma rede.
2. No computador, abra **Configurações → Celular**, permita que celulares pareados se conectem e escolha **Mostrar o código**.
3. No app, toque em **Conectar computador** e leia o código. Para digitar, informe o endereço e os seis dígitos, e confira se o celular mostra os mesmos caracteres que o computador.

```bash
locdev mobile pair            # vê, inicia e para
locdev mobile pair --full     # também edita arquivos e roda comandos
locdev mobile list
locdev mobile access ID watch # tira o acesso completo
locdev mobile remove ID
locdev mobile off             # nenhum celular conecta; os pareamentos ficam
```

O código vale para um celular e por cinco minutos. Depois disso, o app volta sozinho.

## O que o celular pode fazer

| Acesso   | O que inclui                                                                                              |
| -------- | --------------------------------------------------------------------------------------------------------- |
| Normal   | projetos, serviços, logs, requisições, e-mails capturados, iniciar, parar, reiniciar, abrir na rede local |
| Completo | tudo isso, mais os arquivos do projeto, um terminal, atualização de pacotes e Git                         |

> [!WARNING]
> O acesso completo tem o mesmo poder do seu terminal: quem estiver com o celular desbloqueado roda comandos no seu computador. Dê só ao seu próprio celular.

Dá para mudar o acesso ou desparear um celular a qualquer momento, e vale na hora. **Se perder o celular, despareie-o.** Mesmo com acesso completo, um celular não pareia outros, não muda a senha do LocDev nem o desliga.

## Como é protegido

- O LocDev escuta na porta 47831 só enquanto o acesso pelo celular está ligado, e só responde a endereços de rede privada.
- A conexão é criptografada, e o celular confere o certificado do computador com a impressão digital que está no QR.
- O computador guarda só um hash da chave de cada celular. O celular guarda a chave no cofre do sistema.
- Cinco códigos errados cancelam o pareamento, e o LocDev avisa quando um celular é pareado.

## Se não conectar

- O firewall do sistema pode pedir para liberar o `locdevd`, ou bloqueá-lo em silêncio. Libere a porta TCP 47831 em redes privadas.
- Redes de visitantes e alguns roteadores impedem que os aparelhos conversem. Tente outra rede.
- O endereço do computador pode ter mudado: pareie de novo.
- O app só encontra computadores por IPv4, e não pela internet nem por uma VPN com endereços públicos.

A porta fica no [`config.toml`](/docs/configuration), em `[mobile]`; o app espera a 47831. A conexão foi testada com o código do próprio app em um computador, ainda não em celulares físicos.
