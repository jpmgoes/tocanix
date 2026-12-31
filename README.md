# Camoufox App

**Gerenciador de perfis de navegador para macOS, escrito em Rust com [GPUI](https://gpui.rs/).** Abra várias sessões ao mesmo tempo, alterne entre elas pelo teclado e acompanhe pelo app uma sessão iniciada no Terminal.

Por exemplo, você pode manter o Chrome do trabalho em uma janela, consultar uma página no Camoufox dentro do app e deixar um teste no Firefox em segundo plano. Cada perfil tem sua própria pasta de dados, página inicial, modo de abertura e configuração de proxy.

[Instalação](#instalação) · [Primeira sessão](#primeira-sessão) · [CLI para agentes](#cli-para-agentes) · [Provedores](#provedores) · [Guia de uso](docs/guia.md) · [Arquitetura](#arquitetura) · [Testes](#testes)

![Biblioteca de perfis do Camoufox App](Previa.png)

## Instalação

A versão **0.7.0** foi testada no macOS com Apple Silicon. Para compilar, instale o Xcode com as ferramentas de linha de comando, Rust com Cargo (edição 2024), Node.js 22.12 ou posterior e npm. Para reproduzir o ambiente de desenvolvimento, use Rust 1.95.0, Node.js 26.15.1 e npm 12.2.3.

### Executar a partir do código

Na raiz do projeto, instale a ponte do Playwright, baixe o Firefox e inicie o app.

```sh
npm ci
npm run firefox
cargo run --locked
```

Essa sequência já permite usar o perfil **Laboratório**. Os outros provedores podem ser instalados conforme a necessidade.

- **Camoufox** — escolha **Provedores → Camoufox CLI → Baixar**. Para usar o CLI também no Terminal, siga as instruções abaixo.
- **Google Chrome** — instale o navegador em `/Applications/Google Chrome.app` para usar Chrome via Playwright, Browser Use ou Skyvern.
- **Browser Use, Crawl4AI e Skyvern** — instale [uv](https://github.com/astral-sh/uv). O instalador cria um ambiente Python 3.12 separado para cada pacote.
- **CloakBrowser** — a ativação depende de uma licença do fornecedor.

### Usar o Camoufox pelo Terminal

Se quiser que o app reconheça a instalação global, execute os comandos abaixo e reabra o gerenciador.

```sh
npm install -g camoufox-cli@0.8.0
camoufox-cli install
```

A instalação feita pelo painel **Provedores** é privada do app. Ela não adiciona o comando `camoufox-cli` ao seu terminal.

### Gerar o aplicativo para o Finder

Depois de executar `npm ci`, rode o script na raiz do projeto.

```sh
./bundle.sh
```

O script cria `Camoufox.app` na pasta do projeto, inclui o Playwright Core e o adaptador SOCKS5, gera o ícone e verifica a assinatura local *ad hoc*. O pacote usa a compilação de desenvolvimento e depende do Node.js e dos navegadores instalados no Mac. O repositório contém o código para gerar o aplicativo.

## Primeira sessão

1. Em **Todos os perfis**, abra **Laboratório**. O Firefox inicia em modo headless.
2. Clique em **Acessar**, pressione **⌘L** e digite um endereço. O painel mostra a sessão que já está em execução.
3. Volte à biblioteca e clique em **Novo perfil**. Escolha **Firefox · Playwright**, selecione **Janela** e clique em **Salvar e abrir**.
4. Alterne entre as sessões com **⌘1** e **⌘2**. Abra **Logs do CLI** com **⌘J** para acompanhar as operações.
5. Use **Parar** em cada perfil ao terminar. Fechar o gerenciador pode deixar os navegadores em execução.

| Modo | Quando usar |
| --- | --- |
| **Janela** | Para trabalhar na janela nativa, assistir a vídeos ou usar diálogos do sistema. |
| **Embutido** | Para navegar dentro do gerenciador. O painel mostra abas, acompanha o cursor e envia cliques, teclas e rolagem. Pode haver latência. |
| **Headless** | Para manter o navegador em segundo plano e abrir o painel com **Acessar** quando precisar. |

No navegador integrado, clique em **+** ou pressione **⌘T**. Digite o endereço e pressione **Enter**. Use **⌃Tab** para alternar entre abas, **⌘W** para fechar e **⌘⇧T** para reabrir o último endereço web fechado. Veja os [atalhos e limites de cada integração](docs/guia.md#navegação-integrada).

![Navegador integrado com duas abas de uma página local de demonstração](docs/Navegador.png)

Na barra lateral, abra o seletor com a bandeira e escolha **🇧🇷 Português (BR)** ou **🇺🇸 English (US)**. A interface muda imediatamente e mantém a preferência após reiniciar. Os nomes dos perfis, os dados digitados e o idioma do navegador permanecem independentes dessa escolha.

A barra lateral também permite alternar entre **Soft Dark**, **Soft Light** e **Papel**, além de silenciar os efeitos da interface sem afetar o áudio das páginas.

## CLI para agentes

O executável do projeto permite cadastrar perfis persistentes sem abrir o navegador. Execute na raiz do projeto, com o mesmo usuário do macOS que usa o aplicativo.

```sh
./camoufox-app profile create --name "Pesquisa IA" --engine camoufox \
  --mode inside --color '#7254FF' --group "Pesquisa"
./camoufox-app profile list
./camoufox-app --help
```

O novo perfil aparece em **Todos os perfis** no próximo ciclo de leitura, normalmente em até dois segundos. Uma busca ativa pode ocultá-lo. A saída é JSON e inclui um identificador estável. Em caso de erro, o processo retorna código 1 e escreve JSON em stderr. Nomes repetidos são recusados. Consulte a lista antes de repetir uma criação.

Use `--proxy socks5://127.0.0.1:1080` para um servidor SOCKS5 ativo nessa porta. Use `--proxy pending` para impedir a abertura até escolher a conexão. Sem essa opção, o perfil usa conexão direta. Veja a [referência do CLI](docs/guia.md#perfis-pelo-terminal).

No editor, escolha uma das seis cores ou clique na paleta ao lado das amostras para ajustar a cor da raposa e inserir um código HEX.

![Editor de cor em uma biblioteca de demonstração](docs/Cor.png)

## Provedores

Um **provedor** é a integração que inicia e controla o navegador. O Camoufox usa uma versão modificada do Firefox. Para escolher entre o Chrome do Mac e o Firefox distribuído pelo Playwright, selecione **Playwright**. Por isso, sete provedores oferecem oito combinações no editor de perfis.

| Provedor | Navegador | Janela nativa | HTTP, HTTPS e SOCKS5 | Particularidade |
| --- | --- | :---: | :---: | --- |
| [Camoufox CLI](https://github.com/Bin-Huang/camoufox-cli) | Firefox modificado | Sim | Sim | Descobre sessões criadas pelo CLI externo |
| [Playwright](https://github.com/microsoft/playwright) | Chrome ou Firefox | Sim | Sim | Um pacote controla os dois navegadores |
| [Browser Use](https://github.com/browser-use/browser-use) | Chrome | Sim | Não | Usa o inicializador local do pacote Python |
| [Crawl4AI](https://github.com/unclecode/crawl4ai) | Chromium | Sim | Sim | Usa um contexto persistente por perfil |
| [Obscura](https://github.com/h4ckf0r0day/obscura) | Motor próprio | Não | Sim | Prévia embutida experimental |
| [CloakBrowser](https://github.com/CloakHQ/CloakBrowser) | Chromium | Sim | Sim | Baixa o navegador na primeira abertura autorizada |
| [Skyvern](https://github.com/Skyvern-AI/skyvern) | Chrome | Sim | Não | Permite selecionar um subperfil |

A tabela descreve o que os adaptadores deste app oferecem. As integrações com ferramentas de IA usam os navegadores locais. O app não executa agentes nem contrata sessões na nuvem.

Passe o ponteiro sobre o **ⓘ** à direita de um provedor no editor de perfis ou no catálogo. A dica explica quando usar aquela integração. Os [ícones dos projetos](assets/providers/README.md) ficam disponíveis offline.

![Catálogo dos sete provedores com versão instalada, versão disponível e configurações](Provedores.png)

Em **Provedores**, consulte as versões, baixe, atualize ou remova uma integração. Pare as sessões do provedor antes de alterar a instalação. A versão exibida corresponde ao pacote ou binário de integração e pode ser diferente da versão do navegador.

As flags de cada provedor aparecem como botões com **+**. Clique para adicionar uma opção, edite seu valor no campo e clique na opção marcada para removê-la. Em **Padrões de inicialização**, salve, por exemplo, `--locale pt-BR --color-scheme dark` para o Playwright. Se um perfil tiver `--color-scheme light` em **Flags deste perfil**, ele usará o tema claro e manterá o idioma. Consulte a [referência de opções por provedor](docs/guia.md#provedores).

## Sessões do Terminal

Com o CLI global instalado, crie uma sessão com um nome livre.

```sh
camoufox-cli --session exemplo open about:blank
```

Abra **Do terminal → Acessar**. O painel e o CLI controlam a mesma sessão. O monitor reconhece sessões do `camoufox-cli` do usuário atual do macOS. Para encerrar o exemplo, execute no Terminal o comando abaixo.

```sh
camoufox-cli --session exemplo close
```

## Dados e privacidade

- **Perfis** — as preferências ficam em `~/Library/Application Support/Camoufox App/profiles.json`. A pasta `data/<id>/<navegador>/` separa cookies e armazenamento por perfil e integração. Trocar de navegador mantém os dados anteriores. Essa separação não equivale a usar contas distintas do macOS.
- **Proxy** — o campo vazio usa conexão direta. Com um proxy HTTP, HTTPS ou SOCKS5 sem credenciais, o app testa o acesso a `https://example.com/` antes de iniciar. Se o teste falhar, a abertura é bloqueada. O teste não monitora continuamente o tráfego de uma sessão ativa.
- **Logs** — o painel mantém até 300 operações em memória e oculta teclas, URLs de navegação, endereços de proxy e caminhos locais. Revise nomes de perfis e capturas antes de compartilhar um relato de erro.
- **Pacotes** — o catálogo consulta npm, PyPI e GitHub Releases. As instalações gerenciadas ficam em `providers/` dentro da pasta de dados do app. Evite publicar essa pasta ou o conteúdo dos perfis.

O [guia de uso](docs/guia.md) detalha os atalhos, a restauração de instalações originais, o comportamento do proxy e os limites da descoberta de sessões.

## Arquitetura

Ao abrir um perfil, a interface envia o pedido ao gerenciador de sessões em Rust. Ele valida a configuração, confere o provedor e testa o proxy, se houver. Depois inicia o CLI ou um adaptador local. O painel troca mensagens JSON por sockets Unix com o processo responsável pelo navegador.

| Onde começar | Responsabilidade |
| --- | --- |
| [main.rs](src/main.rs) e [views.rs](src/views.rs) | Estado da interface, eventos, biblioteca, editor e painel de navegação |
| [cli.rs](src/cli.rs) | Criação e consulta de perfis por linha de comando |
| [picker.rs](src/picker.rs) e [color_view.rs](src/color_view.rs) | Conversão de cores e seleção visual |
| [relay.rs](src/relay.rs) e [socks.mjs](src/socks.mjs) | Adaptação local de SOCKS5 por sessão |
| [session.rs](src/session.rs) | Persistência, descoberta de sessões, validação de proxy e comunicação local |
| [provider.rs](src/provider.rs) e [install.cjs](src/install.cjs) | Capacidades, opções permitidas, versões e instalação em diretórios separados |
| [catalog.rs](src/catalog.rs) e [catalog_view.rs](src/catalog_view.rs) | Operações em segundo plano e tela de provedores |
| [bridge.cjs](src/bridge.cjs) e [bridge.py](src/bridge.py) | Adaptação das operações do painel às APIs dos navegadores |
| [activity.rs](src/activity.rs) e [console.rs](src/console.rs) | Registro, filtragem e exibição das operações |
| [art.rs](src/art.rs) e [sound.rs](src/sound.rs) | Temas, ilustrações e efeitos sonoros gerados localmente |

## Traduções

Edite [pt-BR.json](locales/pt-BR.json) e [en.json](locales/en.json) em conjunto. O [script de compilação](build.rs) verifica se as chaves e a quantidade de marcadores `{}` coincidem. Os textos são incorporados ao executável. Execute `cargo test --locked --test locales` para conferir a troca de idioma e a compatibilidade com perfis antigos.

## Testes

Para a suíte padrão, prepare o Firefox do Playwright, o Chrome do Mac e o Camoufox CLI global. O teste de bloqueio de proxy verifica os três navegadores.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

A suíte completa também requer `uv` e acesso à internet. Ela baixa pacotes, abre navegadores, testa sessões simultâneas e reproduz um som breve. Use uma pasta temporária curta para separar os dados de teste e respeitar o limite de tamanho dos caminhos de sockets no macOS.

```sh
CAMOUFOX_APP_HOME="$(mktemp -d /tmp/cf-test.XXXXXX)" \
  cargo test --locked -- --include-ignored --test-threads=1
```

[tests/browser.rs](tests/browser.rs) testa as flags e o ciclo de vida das abas. O teste de interação serve uma página local para conferir cliques, cursores e histórico ao alternar entre abas no Camoufox, Chrome e Firefox.

O teste de abertura percorre as integrações disponíveis nesse ambiente e pula o CloakBrowser sem licença. Uma pasta temporária nova não herda os provedores privados da biblioteca principal.

Se a API do GitHub atingir o limite de consultas, o teste `registry_versions` pode falhar ao buscar a versão do Obscura. Para executar os demais testes, acrescente `--skip registry_versions` ao final do comando da suíte completa. Repita a verificação completa após a renovação da cota.

## Como contribuir

Para relatar um problema, informe a versão do macOS, o provedor e sua versão, o modo de abertura e os passos para reproduzir o erro. Se alterar uma integração, atualize a tabela de recursos e cubra as combinações aceitas e recusadas em [tests/providers.rs](tests/providers.rs). Os testes de persistência, sessões externas e proxy ficam em [tests/sessions.rs](tests/sessions.rs).
