# LocDev no celular

O LocDev Mobile, o app para Android, conversa com este computador pela sua rede local: veja quais projetos estão no ar, inicie e pare, leia logs e e-mails capturados e, se você permitir, edite código, rode comandos e atualize pacotes. Nada passa por um servidor nosso.

> [!NOTE]
> O LocDev Mobile chega em breve ao Google Play. Ele precisa do LocDev 0.23 ou mais novo no computador. A versão para iPhone ainda não tem data.

## Parear

1. Coloque o computador e o celular na mesma rede.
2. No computador, abra **Configurações → Celular**, permita que celulares pareados se conectem e escolha **Mostrar o código**.
3. No app, toque em **Conectar computador** e leia o código. Para digitar, informe o endereço e os seis dígitos, e confira se o celular mostra os mesmos caracteres que o computador.

![O código e o QR que pareiam um celular](screenshot:phone-pair)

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

| Acesso   | O que inclui                                                                                                                                                                    |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Normal   | projetos, serviços, logs, requisições, e-mails capturados, iniciar, parar, reiniciar, abrir na rede local                                                                       |
| Completo | tudo isso, mais arquivos, terminal, banco de dados, processos, atualização de pacotes, Git, GitHub, erros do código, backups dos serviços, diagnóstico, link público e webhooks |

![Um celular pareado e o acesso dele](screenshot:phone)

> [!WARNING]
> O acesso completo tem o mesmo poder do seu terminal: quem estiver com o celular desbloqueado roda comandos no seu computador. Dê só ao seu próprio celular.

Dá para mudar o acesso ou desparear um celular a qualquer momento, e vale na hora. **Se perder o celular, despareie-o.** Mesmo com acesso completo, um celular não pareia outros, não muda a senha do LocDev nem o desliga.

## No app

- **Demonstração**: antes de parear, toque em **Ver uma demonstração** para conhecer o app com projetos inventados. Ela não usa a rede nem mexe em computador nenhum, e sai sozinha quando você pareia o seu.
- **Vários computadores**: pareie quantos quiser e troque pelo nome no topo da tela. Todos ficam conectados enquanto o app está aberto.
- **Conexão**: ao fechar o LocDev ou o daemon, o app mostra na hora que o computador saiu. Quando ele volta, o app se reconecta sozinho. Fechar só o app do LocDev não para os sites.
- **Terminal**: os shells deste computador, em abas: bash, zsh e fish; no Windows, PowerShell, Prompt de Comando, Git Bash e WSL. O terminal continua aberto se a conexão cair.
- **Arquivos**: a lista mostra o tipo, o tamanho e a data de cada arquivo, em ordem de nome, data ou tamanho. O caminho no topo volta para qualquer pasta. Imagens (PNG, JPEG, GIF, WebP, BMP, ICO e SVG) abrem com zoom. Markdown abre pronto para ler, com imagens, tabelas e código colorido, e o lápis troca para o texto. Arquivos que o app não mostra, como PDF, podem ser enviados para outro app do celular, até 5 MB.
- **Editor**: cores para cada linguagem e framework, detectados pelo nome e pelo conteúdo do arquivo. No Android, dá para abrir o arquivo com outro editor instalado. Ele recebe os mesmos bytes que estão no computador, e o que você salvar lá volta do mesmo jeito, mesmo depois de sair da tela; sem conexão, vai quando ela voltar. O app avisa quando o computador recebeu. Se o arquivo mudou no computador nesse meio tempo, nada é sobrescrito: a sua versão fica esperando no editor do app.
- **Debug Center**: os erros dos seus projetos, com os repetidos juntos, a requisição e a pilha de chamadas. Toque em uma linha da pilha para abrir o arquivo no ponto do erro.
- **GitHub**: Actions, pull requests e issues do repositório, com a conta conectada no computador. Dá para rodar de novo o que falhou ou cancelar uma execução.
- **Backups dos serviços**: faça um backup dos dados de um banco ou cache, ou restaure um. O serviço para por alguns instantes durante a cópia.
- **Diagnóstico**: as mesmas verificações do `locdev doctor`: DNS, HTTPS, portas, permissões e runtimes.
- **Sobre**: em Configurações, mostra a versão do app do celular e as do aplicativo, do daemon e da CLI do computador conectado.
- **Bloqueio**: em Configurações → Segurança, o app pede a digital, o rosto ou o PIN do celular.

## Como é protegido

- O LocDev escuta na porta 47831 só enquanto o acesso pelo celular está ligado, e só responde a endereços de rede privada.
- A conexão é criptografada, e o celular confere o certificado do computador com a impressão digital que está no QR.
- O computador guarda só um hash da chave de cada celular. O celular guarda a chave no cofre do sistema.
- Cinco códigos errados cancelam o pareamento, e o LocDev avisa quando um celular é pareado.

O que o app guarda e envia está na [privacidade do LocDev Mobile](/mobile-privacy).

## Se não conectar

- O firewall do sistema pode pedir para liberar o `locdevd`, ou bloqueá-lo em silêncio. Libere a porta TCP 47831 em redes privadas.
- Redes de visitantes e alguns roteadores impedem que os aparelhos conversem. Tente outra rede.
- O endereço do computador pode ter mudado. O app procura o computador na mesma rede pelo certificado dele; se não achar, pareie de novo.
- O app só encontra computadores por IPv4, e não pela internet nem por uma VPN com endereços públicos.

A porta fica no [`config.toml`](/docs/configuration), em `[mobile]`; o app espera a 47831. A conexão foi testada com o código do próprio app em um computador, ainda não em celulares físicos.
