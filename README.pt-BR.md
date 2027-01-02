<p align="center">
  <img src="docs/logo.png" width="128" height="128" alt="Tocanix">
</p>

<h1 align="center">Tocanix</h1>

<p align="center">Gerenciador de perfis de navegador para macOS, feito em Rust com <a href="https://gpui.rs/">GPUI</a>.</p>

<p align="center"><a href="README.md">English</a> &nbsp;·&nbsp; <strong>Português (Brasil)</strong></p>

<p align="center">
  <a href="https://github.com/jpmgoes/tocanix/releases/latest">Baixar</a> &nbsp;·&nbsp;
  <a href="docs/guia.md">Guia de uso</a> &nbsp;·&nbsp;
  <a href="#cli-para-agentes">CLI para agentes</a> &nbsp;·&nbsp;
  <a href="#provedores">Provedores</a> &nbsp;·&nbsp;
  <a href="#arquitetura">Arquitetura</a>
</p>

Abra várias sessões ao mesmo tempo, alterne entre elas pelo teclado e acompanhe no app uma sessão iniciada no Terminal. Cada perfil tem sua própria pasta de dados, página inicial, modo de abertura e configuração de proxy.

![Biblioteca de perfis do Tocanix](Previa.png)

Algumas capturas do navegador e do monitor mostram o nome anterior, Camoufox App. O provedor Camoufox CLI continua disponível no Tocanix.

## Instalação

### Instalar no Mac com Apple Silicon

1. Baixe o arquivo `.dmg` na [última versão do Tocanix](https://github.com/jpmgoes/tocanix/releases/latest). O arquivo `.sha256` permite conferir a integridade do download.
2. Abra o DMG, arraste **Tocanix** para **Aplicativos** e ejete o volume.
3. Abra o app em **Aplicativos** e escolha em **Provedores** quais integrações instalar. Para o perfil **Laboratório**, instale o Firefox do Playwright.

![Instalador do Tocanix no Finder](docs/Instalador.png)

O pacote inclui o cliente, o servidor local, Node.js, npm e as bibliotecas da ponte. Navegadores e ferramentas opcionais como `uv` são instalados separadamente. A versão **0.12.0** usa assinatura local *ad hoc*. O macOS pode bloquear a primeira abertura porque o app ainda não tem notarização da Apple.

### Requisitos para desenvolvimento

Para compilar, instale o Xcode com as ferramentas de linha de comando, Rust com Cargo (edição 2024), Node.js 22.12 ou posterior e npm. Para reproduzir o ambiente de desenvolvimento, use Rust 1.95.0, Node.js 26.15.1 e npm 12.2.3.

### Executar a partir do código

Na raiz do projeto, instale a ponte do Playwright, baixe o Firefox e inicie o app.

```sh
npm ci
npm run firefox
cargo build --locked --bins
./target/debug/tocanix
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

O script cria `Tocanix.app` na pasta do projeto, inclui o Playwright Core e o adaptador SOCKS5, gera o ícone e verifica a assinatura local *ad hoc*. O pacote usa a compilação de desenvolvimento e depende do Node.js e dos navegadores instalados no Mac. O repositório contém o código para gerar o aplicativo.

### Gerar o instalador

No macOS, use o Swift do Xcode, [uv](https://github.com/astral-sh/uv) e a distribuição oficial do Node.js com o arquivo de licença e o npm no mesmo prefixo. Para gerar o pacote arm64, use um ambiente nativo Apple Silicon.

```sh
npm ci
./installer.sh
(cd dist && shasum -a 256 -c Tocanix-*.dmg.sha256)
```

O script cria uma compilação otimizada em uma pasta temporária dentro de `target`, desenha o fundo em duas resoluções e gera a imagem de disco em `dist`. Antes de entregar o arquivo, verifica o volume montado, a assinatura do aplicativo, o atalho para Aplicativos e a versão do CLI.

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

As abas mostram o ícone de cada site quando disponível. Use **⌘C** e **⌘V** para copiar e colar texto. No Camoufox, clique em **Adicionar atalho** na nova aba para salvar um link no perfil. Nos perfis locais de Camoufox, Firefox e Chrome, o botão de quebra-cabeça abre o [painel de extensões](docs/guia.md#extensões).

![Navegador integrado com duas abas de uma página local de demonstração](docs/Navegador.png)

Na barra lateral, abra o seletor com a bandeira e escolha **🇧🇷 Português (BR)** ou **🇺🇸 English (US)**. A interface muda imediatamente e mantém a preferência após reiniciar. Os nomes dos perfis, os dados digitados e o idioma do navegador permanecem independentes dessa escolha.

A barra lateral também permite alternar entre **Soft Dark**, **Soft Light** e **Papel**, além de silenciar os efeitos da interface sem afetar o áudio das páginas.

## Monitor de perfis

Abra **Monitor** na barra lateral com **⇧⌘M**. Cada perfil em execução tem um cartão. O cartão mostra a aba selecionada ou uma grade com todas as abas, conforme a escolha salva naquele perfil. Clique em uma miniatura para interagir com a página e pressione **Esc** para voltar ao monitor.

![Monitor com dois perfis e quatro páginas abertas, Google, YouTube, GPUI e Wikipédia](docs/Monitor.png)

No navegador integrado, use os dois ícones ao lado de **+** ou **⌘G** para alternar entre a faixa de abas e a grade. O app salva a escolha imediatamente. Abrir uma miniatura é uma ação temporária e mantém o padrão do perfil. As capturas se renovam enquanto a grade está aberta. A frequência varia com a quantidade de páginas e o tempo de captura do provedor. Veja os [detalhes e limites](docs/guia.md#monitor-e-grade-de-abas).

### Acompanhar agentes

Cada agente pode controlar uma aba pelo CLI do projeto e escolher seu nome e sua cor. O Monitor mostra o cursor em movimento, um pulso no clique e uma borda ao redor da página. Para ver três agentes no mesmo perfil, escolha a grade e dê a cada agente um identificador de aba diferente.

![Seis cursores no Monitor, três no Camoufox e três no Firefox](docs/Agentes.png)

No teste da imagem, seis agentes inspecionaram suas abas, clicaram no campo e escolheram dois temas cada um. Um script executou as seis sequências de busca em paralelo. Os títulos de destino confirmaram as 12 pesquisas na Wikipédia.

### Listas e grades virtualizadas

A biblioteca, o acesso rápido, o catálogo de provedores e as grades usam `uniform_list` do GPUI. O cliente monta as linhas visíveis e uma linha de medição. A faixa de abas usa `h_virtual_list` e os logs usam `ListState` para acomodar mensagens de alturas diferentes. Os ícones de cores personalizadas são gerados sob demanda. Nas listas e grades, o degradê de cada borda indica se ainda há conteúdo naquela direção. Ele desaparece ao chegar à extremidade.

O Monitor verifica a área visível de cada grade, inclusive dentro dos cartões. Quando uma prévia sai da tela, o cliente libera a imagem e deixa de agendar capturas para ela. As abas seguem abertas. As consultas periódicas continuam detectando sessões externas e só voltam a enviar a lista de perfis salvos quando o arquivo muda. A biblioteca completa permanece disponível em memória para buscas.

Ao atualizar para 0.12.0, atualize também o servidor da VPS. A versão do protocolo precisa coincidir nas duas máquinas.

## CLI para agentes

O executável do projeto permite cadastrar perfis persistentes sem abrir o navegador. Execute na raiz do projeto, com o mesmo usuário do macOS que usa o aplicativo. Se instalou pelo DMG, substitua `./tocanix` por `/Applications/Tocanix.app/Contents/MacOS/tocanix`.

```sh
./tocanix profile create --name "Pesquisa IA" --engine camoufox \
  --mode inside --layout grid --color '#7254FF' --tags "Pesquisa,QA"
./tocanix profile list
./tocanix --help
```

O novo perfil aparece em **Todos os perfis** no próximo ciclo de leitura, normalmente em até dois segundos. Uma busca ativa pode ocultá-lo. A saída é JSON e inclui um identificador estável. Em caso de erro, o processo retorna código 1 e escreve JSON em stderr. Nomes repetidos são recusados. Consulte a lista antes de repetir uma criação.

Use `--proxy socks5://127.0.0.1:1080` para um servidor SOCKS5 ativo nessa porta. Use `--proxy pending` para impedir a abertura até escolher a conexão. Sem essa opção, o perfil usa conexão direta. Veja a [referência do CLI](docs/guia.md#perfis-pelo-terminal).

No editor, escolha uma das seis cores ou clique na paleta ao lado das amostras para ajustar a cor da raposa e inserir um código HEX.

![Editor de cor em uma biblioteca de demonstração](docs/Cor.png)

Para dirigir uma sessão, abra o perfil criado e copie o campo `id` de `profile list`. Substitua os valores de exemplo e use o campo `tab` de `tabs`, que pode diferir da posição visual da aba.

```sh
perfil='cf-0123456789abcdef'
./tocanix agent "$perfil" tabs
aba='1'
./tocanix agent "$perfil" "$aba" Luna '#BC70FF' inspect
./tocanix agent "$perfil" "$aba" Luna '#BC70FF' move 120 80
```

Veja [como abrir abas, clicar, digitar e liberar o cursor](docs/guia.md#controle-por-aba). Em **Novo perfil** e **Editar perfil**, o campo [Tags](docs/guia.md#tags) aceita várias etiquetas separadas por vírgula. Abra **Tags** ao lado da busca ou no **Monitor** para marcar várias etiquetas. O filtro mostra os perfis com pelo menos uma das etiquetas selecionadas. A opção **Sem tags** inclui perfis sem etiqueta.

## Servidor local ou VPS

O padrão é **Local**. Em **Servidor → VPS · SSH**, informe um destino SSH confiável e o caminho do `tocanix-server` da mesma versão. Clique em **Testar** e depois em **Conectar**. Cada destino tem sua própria biblioteca e executa os navegadores na máquina escolhida. Use `./tocanix --remote profile list` para consultar a VPS selecionada. [Preparar a VPS e voltar ao modo local](docs/guia.md#servidor-local-ou-vps).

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

A tabela descreve o que os adaptadores deste app oferecem. Os navegadores rodam no servidor selecionado. O agente é um processo externo que chama o CLI do projeto. O app não inclui um modelo de IA.

Passe o ponteiro sobre o **ⓘ** à direita de um provedor no editor de perfis ou no catálogo. A dica explica quando usar aquela integração. Os [ícones dos projetos](assets/providers/README.pt-BR.md) ficam disponíveis offline.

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

**Atualização do Camoufox App** — O Tocanix mantém os perfis, as preferências e os provedores no diretório antigo se a nova pasta ainda não existir. O script `./camoufox-app` continua disponível na raiz do projeto para automações existentes. Atualize os caminhos absolutos de scripts que apontem para o nome antigo da pasta do projeto. [Veja os diretórios e as regras de compatibilidade](docs/guia.md#compatibilidade).

- **Perfis** — as preferências ficam em `~/Library/Application Support/Tocanix/profiles.json`. A pasta `data/<id>/<navegador>/` separa cookies e armazenamento por perfil e integração. Trocar de navegador mantém os dados anteriores. Essa separação não equivale a usar contas distintas do macOS.
- **Proxy** — selecione **Direto**, **SOCKS5**, **HTTP** ou **HTTPS**. O editor exibe o campo de endereço e o botão **Testar** quando o protocolo exige um servidor. Browser Use e Skyvern ocultam esses controles. Com um proxy HTTP, HTTPS ou SOCKS5 sem credenciais, o app testa o acesso a `https://example.com/` antes de iniciar. Se o teste falhar, a abertura é bloqueada. O teste não monitora continuamente o tráfego de uma sessão ativa.
- **Logs** — o painel mantém até 300 operações em memória e oculta teclas, URLs de navegação, endereços de proxy e caminhos locais. Revise nomes de perfis e capturas antes de compartilhar um relato de erro.
- **Pacotes** — o catálogo consulta npm, PyPI e GitHub Releases. As instalações gerenciadas ficam em `providers/` dentro da pasta de dados do app. Evite publicar essa pasta ou o conteúdo dos perfis.

O [guia de uso](docs/guia.md) detalha os atalhos, a restauração de instalações originais, o comportamento do proxy e os limites da descoberta de sessões.

## Arquitetura

O pacote contém dois executáveis. O **cliente** abre a janela GPUI e inicia o **servidor Rust** localmente ou por SSH. Somente o servidor grava a biblioteca, gerencia os provedores, testa proxies e conversa com os navegadores. A interface também encaminha comandos de terminal ao executável do servidor.

```mermaid
flowchart LR
    A[Cliente GPUI] <-->|processo local ou SSH| B[Servidor Rust]
    C[CLI de perfis e agentes] --> B
    B --> D[Biblioteca do servidor]
    B --> E[Instaladores]
    B <-->|Sockets Unix| F[Camoufox CLI e adaptadores]
    F --> G[Navegadores]
```

O protocolo identifica cada pedido e intercala respostas, progresso de instalação, movimentos de agentes e logs. As imagens seguem o cabeçalho JSON em RGBA no modo local e em JPEG pelo SSH. O servidor encerra ao receber o fim do canal. Os processos de navegador podem continuar ativos e ser redescobertos ao reabrir o app.

Para compilar cada parte separadamente, execute na raiz do projeto. No modo local, a interface procura o servidor na mesma pasta.

```sh
cargo build --locked --no-default-features --features server --bin tocanix-server
./target/debug/tocanix-server profile list
cargo build --locked --no-default-features --features desktop --bin tocanix
./target/debug/tocanix
```

| Onde começar | Responsabilidade |
| --- | --- |
| [Cliente](src/client/main.rs) e [telas](src/client/views.rs) | Janela GPUI, biblioteca, editor, navegação e atalhos |
| [Filtro da biblioteca](src/client/profile_rows.rs) | Índices de perfis reutilizados entre quadros da interface |
| [Monitor](src/client/monitor.rs) e [grades](src/client/monitor_view.rs) | Agenda de atualização, imagens em memória e disposição das miniaturas |
| [Agentes](src/server/agents.rs) e [cursores](src/client/cursors.rs) | Roteamento por aba e desenho sobre as prévias |
| [Servidor selecionado](src/client/server.rs) | Destino SSH, autenticação externa e troca de biblioteca |
| [Cliente IPC](src/client/ipc.rs) e [servidor](src/server/main.rs) | Conexão, comandos, respostas e limites de concorrência |
| [Tipos compartilhados](src/shared/mod.rs) e [protocolo](src/shared/protocol.rs) | Perfis, abas, opções e mensagens |
| [CLI](src/server/cli.rs) e [sessões](src/server/session.rs) | Biblioteca, descoberta, verificação de proxy e captura de páginas |
| [Provedores](src/server/provider.rs) e [instalador](src/server/install.cjs) | Versões e instalações gerenciadas |
| [Node](src/server/bridge.cjs) e [Python](src/server/bridge.py) | Adaptação das operações às APIs dos navegadores |
| [Relay](src/server/relay.rs) e [SOCKS5](src/server/socks.mjs) | Adaptação local por sessão |
| [Operações](src/shared/activity.rs) e [console](src/client/console.rs) | Registro, filtragem e exibição de logs |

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
TOCANIX_HOME="$(mktemp -d /tmp/cf-test.XXXXXX)" \
  cargo test --locked -- --include-ignored --test-threads=1
```

[tests/service.rs](tests/service.rs) inicia o servidor real, confere a persistência da grade e verifica capturas distintas de duas páginas locais sem trocar a seleção. Também valida o identificador, a cor e a posição do cursor e recusa ações fora da página ou em abas inexistentes.

Para testar o transporte SSH no próprio Mac, rode `cargo build --locked --bins` e `uv run --python 3.12 --with asyncssh python tests/ssh_loopback.py`. O [teste SSH](tests/ssh_loopback.py) cria chaves temporárias, inicia um serviço restrito ao endereço de loopback, abre uma aba no Chrome de teste e confere se o servidor entrega o cursor do agente e a miniatura JPEG.

[tests/browser.rs](tests/browser.rs) testa as flags e o ciclo de vida das abas. O teste de interação serve uma página local para conferir cliques, cursores e histórico ao alternar entre abas no Camoufox, Chrome e Firefox.

O teste de abertura percorre as integrações disponíveis nesse ambiente e pula o CloakBrowser sem licença. Uma pasta temporária nova não herda os provedores privados da biblioteca principal.

Se a API do GitHub atingir o limite de consultas, o teste `registry_versions` pode falhar ao buscar a versão do Obscura. Para executar os demais testes, acrescente `--skip registry_versions` ao final do comando da suíte completa. Repita a verificação completa após a renovação da cota.

## Como contribuir

Para relatar um problema, informe a versão do macOS, o provedor e sua versão, o modo de abertura e os passos para reproduzir o erro. Se alterar uma integração, atualize a tabela de recursos e cubra as combinações aceitas e recusadas em [tests/providers.rs](tests/providers.rs). Os testes de persistência, sessões externas e proxy ficam em [tests/sessions.rs](tests/sessions.rs).
