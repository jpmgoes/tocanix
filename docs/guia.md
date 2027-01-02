<p align="center">
  <img src="logo.png" width="84" height="84" alt="Tocanix">
</p>

<h1 align="center">Guia de uso do Tocanix</h1>

<p align="center"><a href="README.md">English</a> &nbsp;·&nbsp; <strong>Português (Brasil)</strong></p>

As capturas de versões anteriores ainda mostram Camoufox na barra lateral. Use `tocanix` para o aplicativo e `camoufox-cli` para o provedor.

[Voltar ao README](../README.pt-BR.md) · [Monitor](#monitor-e-grade-de-abas) · [Provedores](#provedores) · [Logs do CLI](#logs-do-cli) · [Sessões do terminal](#sessões-do-terminal) · [Proxy](#proxy) · [Solução de problemas](#solução-de-problemas)

## Primeiro uso

Abra **Tocanix.app** com dois cliques. O aplicativo cria três perfis iniciais editáveis no primeiro uso. Nenhum deles importa os dados de outros navegadores.

1. Clique em **Novo perfil**, escolha nome, cor e navegador.
2. Escolha o modo de abertura e, se quiser, informe a página inicial e o proxy.
3. Clique em **Salvar e abrir**. Para abrir outro perfil, volte a **Todos os perfis**. O primeiro continua ativo.
4. Clique no nome de uma sessão na lateral ou use **⌘1** a **⌘9** para alternar. Use os atalhos abaixo para navegar sem sair do teclado.
5. Use **Parar** para encerrar a sessão do perfil. Edite com o botão de ajustes ao lado de **Abrir**. É possível trocar o navegador e o modo com o perfil parado.

| Atalho | Ação |
| --- | --- |
| ⌘N | Criar perfil |
| ⌘F | Focar a busca na biblioteca |
| ⌘T e ⌘W | Abrir uma aba e fechar a atual |
| ⌘⇧T | Reabrir o último endereço web fechado |
| ⌃Tab e ⌃⇧Tab | Alternar entre a próxima aba e a anterior |
| ⌘[ e ⌘] | Voltar e avançar no histórico |
| ⌘R | Recarregar a página |
| ⌘L | Editar o endereço no painel de navegação |
| ⌘1 a ⌘9 | Acessar uma das nove primeiras sessões ativas |
| ⌘J | Exibir ou ocultar os logs |
| ⌘G | Alternar entre abas lado a lado e grade, salvando a escolha |
| ⇧⌘M | Abrir o Monitor de perfis |
| Esc | Fechar os logs ou voltar de uma miniatura à grade de origem |
| ⌘Q | Sair do gerenciador |

**Sons do app** fica na barra lateral, acima de Aparência. A chave liga ou silencia os efeitos e mantém a escolha ao reabrir. Os sete sons são gerados em Rust e reproduzidos localmente pelo macOS. Há efeitos para cliques leves, botões em relevo, troca de painéis, abertura e encerramento de sessões, confirmações e avisos. A chave só controla a interface. O áudio das páginas permanece independente.

Cada combinação de perfil e navegador tem sua própria pasta. Ao mudar de navegador, os dados anteriores ficam guardados para quando você voltar. O isolamento dos dados do navegador não substitui contas separadas do macOS.

| Modo | Funcionamento |
| --- | --- |
| Embutido | Inicia sem janela externa e abre um painel interativo com imagens da página. Aceita cliques, teclas, rolagem, endereço, navegação e troca de abas. |
| Janela | Inicia com a janela nativa do navegador. É o modo recomendado para vídeo, arrastar e soltar, extensões, diálogos do sistema e digitação mais intensa. |
| Headless | Executa em segundo plano. **Acessar** conecta o painel interativo sem reiniciar o navegador. |

## Tags

Em **Novo perfil** ou **Editar perfil**, digite uma etiqueta e confirme com **Enter** ou **Adicionar**. Para inserir várias de uma vez, use vírgulas. Remova uma pelo **×** e clique em **Salvar**. A busca encontra os perfis pelas etiquetas. Há espaço para 12 etiquetas de até 48 caracteres. `SPK` e `spk` contam como uma só. A primeira grafia é mantida.

### Filtrar perfis por tags

Clique em **Tags** ao lado da busca na biblioteca ou no cabeçalho do **Monitor**. Marque quantas opções quiser. A lista é atualizada a cada clique. Se marcar **Crash** e **SPK**, verá perfis com uma dessas tags ou com as duas, sem duplicação. **Sem tags** inclui os perfis que ainda não receberam etiquetas.

- Digite para localizar uma tag. Use ↑ e ↓ para navegar e **Enter** para marcar ou desmarcar. **Esc** ou **Concluir** fecha o menu mantendo a seleção. Ao reabrir, as tags marcadas ficam no topo.
- Os números do menu contam os perfis por tag no momento da abertura. Na biblioteca, consideram todos os perfis. No monitor, consideram os ativos. A busca de perfis e a seção da biblioteca restringem os resultados da lista.
- A seleção acompanha a navegação entre a biblioteca e o monitor. **Limpar filtro** remove só a seleção de tags. Salvar um perfil, trocar de servidor ou reiniciar o aplicativo também reinicia a seleção.

![Campo de tags com Crash, SPK e Pesquisa](Tags.png)

Os grupos antigos aparecem como etiquetas. Para os perfis importados com grupo Crash e nota spk, o editor também apresenta SPK como etiqueta. As demais notas continuam separadas. A leitura mantém os arquivos originais intactos até você salvar uma edição.

## Perfis pelo terminal

O comando `tocanix profile create` cria um registro na biblioteca, mesmo com a janela fechada. O comando `camoufox-cli open` inicia uma sessão do provedor que aparece em **Do terminal** enquanto estiver ativa. Os dois comandos têm finalidades diferentes.

O script `./tocanix` usa o executável de `Tocanix.app` quando presente. Se alterar o código, rode `./bundle.sh` para atualizar o pacote. Sem pacote, o script usa Cargo. Se instalou pelo DMG, substitua `./tocanix` por `/Applications/Tocanix.app/Contents/MacOS/tocanix`. O agente e o app devem compartilhar o mesmo usuário e o mesmo diretório de dados. A variável opcional `TOCANIX_HOME` seleciona uma biblioteca separada.

| Opção de `profile create` | Uso |
| --- | --- |
| `--name` | Obrigatório. De 1 a 48 caracteres, único na biblioteca. |
| `--engine` | `camoufox` por padrão. Também aceita `chrome`, `firefox`, `browser-use`, `crawl4ai`, `obscura`, `cloakbrowser` e `skyvern`. |
| `--mode` | `inside` por padrão, `window` ou `headless`. |
| `--layout` | `tabs` por padrão ou `grid` para iniciar com as abas em miniatura. |
| `--color` | Seis dígitos em hexadecimal, por exemplo `'#7254FF'`. Omitir seleciona uma cor da paleta. |
| `--tags` | Etiquetas separadas por vírgulas, como `"QA,Pesquisa"`. A lista de saída inclui as etiquetas no campo `tags`. |
| `--group` e `--note` | Grupo e anotação visíveis e pesquisáveis, com até 48 e 240 caracteres. |
| `--url` | Página inicial HTTP ou HTTPS. O padrão é uma página em branco. |
| `--proxy` | HTTP, HTTPS, SOCKS5 ou `pending` para bloquear a abertura até a configuração. Omitir permite conexão direta. |
| `--flags` | Uma única string com opções aceitas pelo provedor, por exemplo `'--locale pt-BR'`. |

`profile list` retorna `profiles` e `profile create` retorna `profile`. Use `id` para identificar o perfil, `running` para verificar a sessão, `layout` para conferir a visualização e `connection` para consultar o protocolo. A resposta omite o endereço do proxy, as notas, as flags e a página inicial. Evite colocar segredos em argumentos ou nomes de perfis. A criação valida a configuração. O teste de conectividade ocorre na abertura.

O app grava as alterações sob bloqueio e substitui o arquivo de forma atômica. O editor aberto conserva o rascunho durante a atualização. Caso outra janela tenha modificado o mesmo perfil, reabra o editor antes de salvar.

## Controle por aba

Abra um perfil salvo em modo **Embutido** ou **Headless** e escolha a grade com **⌘G**. Se a sessão já estava aberta quando você atualizou para a versão 0.10, pare e abra novamente para carregar o adaptador. Execute `./tocanix profile list` e localize seu `id` com `running` igual a `true`.

1. Consulte `./tocanix agent "$perfil" tabs`. Cada entrada contém `tab`, `index` e `active`. Para abrir uma aba adicional, use `./tocanix agent "$perfil" new`. O resultado contém o novo `tab`.
2. Entregue a cada agente uma aba diferente com identificador preenchido, um nome de até 24 caracteres e uma cor HEX. O identificador vale durante a sessão. Liste novamente após fechar uma aba ou reiniciar o navegador.
3. Execute as ações no formato `./tocanix agent PERFIL ABA NOME COR AÇÃO [argumentos]`. Confira a aba pelo título antes de agir. Para mover o cursor e pesquisar manualmente, substitua os identificadores do exemplo e use o centro do campo retornado por `inspect`.

```sh
perfil='cf-0123456789abcdef'
aba='1'
luna() {
  ./tocanix agent "$perfil" "$aba" Luna '#BC70FF' "$@"
}
luna open https://www.wikipedia.org/
luna inspect
# Se search devolver [611,491], use essas coordenadas.
luna move 611 491
luna click 611 491
luna type Nebula
luna press Enter
luna inspect
luna scroll 240
luna release
```

| Ação | Resultado |
| --- | --- |
| `inspect` | Retorna título, largura, altura e `search` com o centro de um campo de busca reconhecido ou `null`. |
| `open URL` | Navega na aba escolhida após a verificação do proxy. |
| `move X Y` e `click X Y` | Coordenadas inteiras em pixels da página a partir do canto superior esquerdo. Use as medidas de `inspect`, independentemente do tamanho da miniatura. |
| `type TEXTO` e `press TECLA` | Digita até 256 caracteres por chamada ou envia uma tecla. A cobertura de caracteres especiais varia por provedor. |
| `scroll N` | Valor entre −4000 e 4000. Valores negativos sobem a página. |
| `release` | Remove a identificação do agente da aba e mantém a sessão aberta. |

O marcador acompanha o último agente que agiu em cada aba e some após 30 segundos sem atividade. A identificação é visual e não bloqueia outros usuários. Chamadas diretas ao CLI de terceiros não comunicam o nome e a cor ao app. O canal de cursores transmite posição, ação e identificação, sem gravar o texto digitado. Evite credenciais nos comandos, pois os argumentos podem ficar no histórico do terminal. Use **⌘J** para acompanhar as operações.

## Servidor local ou VPS

![Seleção de servidor e teste de SSH](Servidor.png)

**Local** usa o servidor incluído no aplicativo. Para uma VPS, prepare um usuário dedicado com acesso SSH por chave, verifique a identidade do host no Mac e use o mesmo código do cliente. No servidor, instale Rust, Node.js e as dependências de sistema dos navegadores. Na pasta do projeto, execute os comandos abaixo para preparar o Firefox.

```sh
npm ci
npm run firefox
cargo build --locked --no-default-features --features server --bin tocanix-server
./target/debug/tocanix-server --version
```

Mantenha a pasta do projeto e o `node_modules` no servidor. Confira se o Node está no PATH do usuário em uma conexão SSH sem terminal. Em **Servidor → VPS · SSH**, informe `usuario@host` ou um alias do arquivo `~/.ssh/config`. Configure porta personalizada e chave no alias. Use `tocanix-server` se estiver no PATH ou um caminho absoluto sem espaços, como `/opt/tocanix/target/debug/tocanix-server`.

**Testar** confere versão e leitura da biblioteca, que pode ser inicializada no primeiro acesso. **Conectar** salva a escolha em `desktop-server.json` no Mac. Para voltar, escolha **Local → Conectar**. A troca mantém as sessões anteriores no servidor de origem. Os perfis, proxies, instalações e dados dos navegadores ficam em cada máquina. O diretório padrão do servidor Linux é `~/.local/share/tocanix`.

O app inicia o serviço por SSH com verificação da chave do host e sem pedir senha. Não é necessário abrir uma porta da aplicação. Use uma máquina de confiança, pois ela terá acesso aos dados das sessões remotas. Em uma VPS sem ambiente gráfico, use **Embutido** ou **Headless**. O suporte de cada provedor depende da plataforma e das dependências instaladas. O transporte foi testado em SSH local no macOS. A implantação em uma VPS Linux externa continua pendente de validação.

Por padrão, o terminal opera na biblioteca local mesmo com a interface conectada a uma VPS. Para usar a VPS selecionada, coloque `--remote` antes do comando, como em `./tocanix --remote profile list` ou `./tocanix --remote agent "$perfil" tabs`. Sem uma VPS selecionada, esses comandos falham.

## Cores

Em **Novo perfil** ou **Editar perfil**, clique no botão da paleta. Selecione a matiz na faixa e arraste no quadrado para ajustar saturação e brilho, ou digite seis dígitos no campo HEX. **Aplicar** ou Enter confirma a cor no rascunho. Esc cancela a prévia. Clique em **Salvar** para gravar o perfil. Para voltar à paleta padrão, clique em qualquer amostra.

## Navegação integrada

**Acessar** conecta o painel à sessão atual. Clique em **+** para abrir uma aba com a barra de endereço em foco. Use o ícone de expansão ao lado de **Ir** para ocultar ou mostrar a biblioteca. Clique no título para trocar de aba ou no **×** para fechá-la. Fechar a última aba mantém o perfil ativo com uma página em branco. Use **Parar** na biblioteca para encerrar o perfil.

**⌘⇧T** recupera somente o endereço HTTP ou HTTPS, sem restaurar formulários ou o histórico da página. O painel guarda até 12 endereços fechados durante a visualização. Sair do painel descarta essa lista.

O ponteiro muda de forma sobre links e campos de texto. Os adaptadores Playwright encaminham movimento, pressão e soltura do mouse. No Camoufox CLI, o painel consulta o elemento sob o ponteiro e envia um evento de movimento à página. Alguns efeitos de passagem do mouse e gestos de arrastar exigem a janela nativa.

Chrome e CloakBrowser tentam transmitir imagens via CDP e podem recorrer a capturas. Os demais adaptadores usam capturas sucessivas. Pode haver latência. Se a sessão já estava aberta ao atualizar o app, pare e reabra o perfil para carregar o novo adaptador.

A barra de abas exibe o ícone de cada site. Um globo aparece durante o carregamento ou quando o navegador não fornece o ícone. Em um perfil Camoufox embutido gerenciado pelo Tocanix, clique em **Adicionar atalho** na nova aba, digite um nome e um endereço e salve. Cada perfil guarda seus próprios atalhos.

Clique na página para usar **⌘A**, **⌘C**, **⌘X** e **⌘V**. É possível colar até 1 MiB de texto simples por vez. Os comandos de copiar e recortar ignoram campos de senha.

### Extensões

A opção **Gerenciar extensões no modo embutido** vem ativada nos perfis locais de Camoufox, Firefox e Chrome. Você pode alterá-la no editor do perfil. Clique no botão de quebra-cabeça para abrir uma extensão instalada ou escolha **Gerenciar** para ativar e desativar extensões. Se a instalação exigir uma confirmação nativa do navegador, use o modo **Janela** para instalar pela loja e volte ao modo **Embutido**.

O Bitwarden é opcional. Instale a extensão separadamente em cada perfil em que quiser usá-la. Ative as sugestões nos campos de formulário nas configurações de preenchimento automático do Bitwarden. Quando o Tocanix mostrar um pedido de chave de acesso do Bitwarden, confira o site e a conta antes de confirmar. Pressione **Esc** para voltar à aba.

## Monitor e grade de abas

Na faixa de abas, ao lado de **+**, clique no ícone de quatro quadrados. Cada miniatura acompanha uma aba e mostra o conteúdo da página com o domínio e o título acima da imagem. Use o botão de expansão para ocultar a barra lateral ou o **×** para fechar a aba. Clique na imagem para entrar na página. Pressione **Esc** para voltar à grade. Para mudar o padrão de volta, clique no ícone com dois retângulos. O servidor salva essa escolha no perfil mesmo durante a execução. Sessões externas sem perfil cadastrado mantêm a escolha apenas durante a sessão do app.

![Google, YouTube, GPUI e Wikipédia em quatro abas de um perfil temporário](Abas.png)

Em **Monitor**, a interface acompanha os perfis ativos e as sessões do terminal detectadas. Selecione o nome do perfil para abrir sua visualização padrão ou clique diretamente em uma imagem para entrar na aba correspondente. **Esc** retorna ao monitor. Um perfil com o modo de abas lado a lado mostra a página selecionada no painel. A seleção pode diferir da aba em primeiro plano na janela nativa.

- Role sobre as abas de um perfil para ver as próximas linhas. Ao chegar ao limite da grade, continue rolando para percorrer os outros perfis. Também é possível rolar sobre os cabeçalhos dos cartões.
- O Monitor só pede novas imagens das prévias que aparecem na área visível, inclusive quando há uma grade dentro de outra. Uma captura iniciada antes da rolagem pode terminar em segundo plano. Ao voltar, a prévia recebe uma nova imagem. Sair da área visível mantém a sessão em execução.
- As grades usam capturas periódicas. O app solicita até quatro miniaturas em paralelo e prioriza a que aguarda há mais tempo. Com até quatro páginas visíveis, a imagem pode chegar a 1024 × 640 pixels. Com mais páginas, o limite é 560 × 350. Se uma captura falhar, a miniatura indica que está mostrando a última imagem recebida. O app libera as imagens ao sair da grade e não cria uma gravação em disco.
- As consultas de abas acompanham aberturas e fechamentos. O Camoufox embutido ou headless associa automaticamente um identificador às abas abertas por links. Em janelas nativas e sessões externas do CLI, clique uma vez na aba sem identificador para conectá-la. Isso evita que o monitor troque o foco da janela por conta própria. Para adaptadores anteriores à versão 0.8, pare e reabra o perfil para carregar o suporte à captura por aba.
- Uma sessão desconectada sai da grade. No teste local com Chrome 159 headless no macOS, o navegador recebeu SIGTERM depois de cerca de 30 segundos, inclusive em uma execução isolada de Playwright. A origem do sinal não foi identificada. Camoufox e Firefox mantiveram as prévias no teste prolongado.

## Aparência

A transição entre painéis e temas combina movimento e opacidade, com desfoque na ilustração e na entrada da prévia. Os três temas usam a fonte do sistema com kerning. Papel usa também Iowan Old Style nos títulos. A arte em pixels é gerada em Rust.

## Idioma

![Seletor de idioma aberto no editor de perfil, com duas flags do Playwright selecionadas](Controles.png)

Abra o seletor de idioma na barra lateral e escolha **🇧🇷 Português (BR)** ou **🇺🇸 English (US)**. A troca atualiza campos, botões, dicas e mensagens novas. Registros anteriores conservam o texto gerado na hora da operação. A opção `--locale` dos navegadores é independente do idioma da interface.

## Provedores

![Versões, recursos e opções dos provedores](../Provedores.png)

Passe o ponteiro sobre o ícone de informação à direita de cada opção para ver quando usar o provedor. A dica também está disponível em **Novo perfil**.

Abra **Provedores** na barra lateral. A primeira visita consulta os registros oficiais npm, PyPI e GitHub Releases. Use **Verificar versões** para consultar novamente. Os números são versões dos pacotes de integração. No Obscura, a versão corresponde ao binário. As versões do Chrome do Mac e de binários baixados pelo fornecedor são independentes.

- **Baixar** prepara uma cópia privada. **Atualizar** instala a versão estável mais recente, inclusive quando precisa reinstalar a mesma versão. A versão anterior fica em uso até a validação do novo pacote. Acompanhe as etapas em **Logs do CLI** e mantenha o app aberto até concluir.
- **Remover** pede confirmação e mantém dados e flags. Uma instalação com origem **Do app** é excluída. Uma cópia original do terminal ou incluída no aplicativo é desativada. **Usar original** a reativa. O app preserva pacotes globais, caches compartilhados do fornecedor, licenças e o Chrome do sistema.
- Pare as sessões do provedor antes de alterar o pacote. Mudar entre provedores em um perfil seleciona pastas de dados diferentes. Para manter as opções de uma integração, salve-as nos padrões do provedor. Trocar o provedor no editor limpa o campo de flags específicas do perfil.
- Em **Padrões de inicialização**, use **Exemplo**, edite e clique em **Salvar**. Para restaurar o padrão do fornecedor use **Limpar** e **Salvar**. No editor do perfil, preencha **Flags deste perfil** para substituir somente as opções desejadas. O botão **Gerenciar** abre o painel e a seta volta ao rascunho.
- Clique em uma flag com **+** para inserir o valor de exemplo. Edite o texto acima para mudar esse valor. A marca **✓** indica as opções presentes no campo. Clique de novo para remover apenas aquela opção. Passe o ponteiro sobre a flag para consultar os valores aceitos.
- São aceitos apenas os nomes e valores listados. As opções usam a forma `--nome valor` ou `--nome=valor`. O app converte as opções em argumentos ou parâmetros do SDK, sem passar comandos pelo shell. Identificadores, pastas, proxy e modos de janela têm controles próprios.

| Pacote | Motor local e limites | Opções disponíveis |
| --- | --- | --- |
| [Camoufox CLI](https://github.com/Bin-Huang/camoufox-cli) | Firefox modificado. Detecta também sessões externas pelo socket. O instalador pode clonar o motor local na mesma versão do CLI. | `--timeout` em segundos, `--locale` |
| [Playwright Core](https://github.com/microsoft/playwright) | Chrome instalado ou Firefox do Playwright. Um pacote controla os dois navegadores. | `--locale`, `--slow-mo`, `--color-scheme` |
| [Browser Use](https://github.com/browser-use/browser-use) | Chrome local pelo LocalBrowser. Sem proxy neste adaptador. | `--viewport`, `--slow-mo` |
| [Crawl4AI](https://github.com/unclecode/crawl4ai) | Chromium próprio pelo BrowserManager com contexto persistente. | `--viewport`, `--accept-downloads` |
| [Obscura](https://github.com/h4ckf0r0day/obscura) | Servidor CDP local. Headless e painel embutido experimental. Sem janela nativa. O app confere o SHA-256 do arquivo de release. | `--max-connections`, `--quiet` |
| [CloakBrowser](https://github.com/CloakHQ/CloakBrowser) | SDK Node. Para ativar, use **Copiar login** e execute o comando no Terminal. A licença fica com o fornecedor. O Chromium é baixado na primeira abertura autorizada. | `--locale`, `--slow-mo` |
| [Skyvern](https://github.com/Skyvern-AI/skyvern) | Chrome local pelo inicializador do pacote Python. Sem proxy neste adaptador. | `--profile-directory`, `--slow-mo` |

As integrações usam sessões locais. O aplicativo não executa tarefas de IA nem contrata sessões na nuvem. No Browser Use e no Skyvern, um proxy preenchido bloqueia a abertura. No Obscura, as páginas podem renderizar de modo diferente dos navegadores convencionais. A licença detectada pelo app ainda precisa ser aceita pelo CloakBrowser.

Os pacotes gerenciados e seus padrões ficam em `~/Library/Application Support/Tocanix/providers/<pacote>/`. Instalações com Python usam ambientes separados do uv. Cada download cria uma nova pasta, e o arquivo `current.json` seleciona a instalação ativa. Os perfis anteriores mantêm as pastas originais.

Os botões têm relevo e se movem ao passar o ponteiro e ao pressionar. As operações em andamento têm indicadores animados na lista de perfis, na conexão, na navegação pelo painel, nos testes de proxy e nos logs.

## Logs do CLI

Use **⌘J** ou **Logs do CLI** para acompanhar o aplicativo sem sair da tela atual.

- A operação mais recente aparece no topo. O painel mostra horário, origem, perfil, operação, resultado e duração. **IPC** identifica pedidos enviados ao processo local já em execução.
- **Só CLI** filtra operações do Camoufox. **Pausar** congela a visualização. **Retomar** atualiza a lista. **Copiar** envia o conjunto filtrado para a área de transferência.
- O histórico guarda até 300 operações na memória até fechar o aplicativo. O painel oculta teclas, endereços de navegação, valores de proxy e diretórios. As capturas repetitivas são representadas pelo início e pelas falhas da prévia.
- O painel mostra o que o aplicativo executa. Detecta a entrada e a saída de sessões externas sem ler o histórico do terminal ou interceptar os comandos enviados por outros programas.

## Sessões do terminal

O monitor local acompanha sockets e arquivos PID do camoufox-cli para o mesmo usuário do Mac a cada 1,25 s. Para experimentar, abra uma sessão no terminal com um nome livre.

```sh
camoufox-cli --session minha-pesquisa open about:blank
```

Em **Do terminal**, clique em **Acessar**. É a mesma página. Mudanças no terminal aparecem no painel, e as interações do painel afetam a sessão. Para encerrar a sessão do exemplo, use o terminal de origem.

```sh
camoufox-cli --session minha-pesquisa close
```

A edição de um perfil Camoufox mostra seu identificador para uso no CLI enquanto o perfil estiver ativo. Uma sessão externa com o mesmo identificador aparece no perfil correspondente. A descoberta depende do protocolo local do CLI npm 0.8.0. Ela indica que o serviço da sessão está ativo. Se a janela tiver sido fechada manualmente e o serviço ainda estiver ativo sem página, encerre a sessão antes de reabrir.

Fechar o gerenciador mantém os processos independentes. Use **Parar** antes de sair se quiser encerrá-los. Por padrão, o CLI iniciado pelo aplicativo tem um limite de inatividade de 24 horas. O painel conectado envia comandos periodicamente.

## Proxy

O app aceita HTTP, HTTPS e SOCKS5 sem credenciais nos provedores com suporte a proxy. Exemplos válidos incluem `http://127.0.0.1:8080`, `https://proxy.example.org:443` e `socks5://127.0.0.1:1080`. No editor, selecione o protocolo e digite apenas `servidor:porta`. Ao colar uma URL completa no campo, o editor identifica o protocolo. Para sair sem proxy, selecione **Direto**. O CLI continua aceitando o endereço completo.

![Seletor de protocolo do proxy em um perfil de teste](Proxy.png)

O Browser Use e o Skyvern ocultam o seletor, o endereço e o botão de teste. Ao migrar um perfil com proxy ou conexão pendente para um desses provedores, clique em **Usar conexão direta** para permitir a troca. Para manter o proxy, volte a um provedor compatível antes de salvar. Se preferir cancelar, o perfil original permanece intacto.

**Testar** verifica a conexão até https://example.com/ com validação TLS e limite de 8 segundos. No SOCKS5, a resolução do destino é solicitada ao servidor. Para compatibilidade com o CLI, o app inicia um adaptador HTTP restrito a `127.0.0.1` em uma porta temporária e testa o caminho completo antes de abrir o navegador. O adaptador acompanha o socket da sessão e pode permanecer ativo após fechar a interface. Outros processos locais podem acessar essa porta enquanto a sessão estiver ativa. O app bloqueia a abertura em caso de falha e não tenta conexão direta.

Para SSH, use a porta de um túnel dinâmico já estabelecido pelo [OpenSSH](https://man.openbsd.org/ssh.1#D) como um proxy SOCKS5 local. Por exemplo, se o túnel escuta em `127.0.0.1:1080`, cadastre `socks5://127.0.0.1:1080`. O app não gerencia chaves SSH nem aceita `ssh://` diretamente.

O teste também se aplica a endereços enviados pelo painel em perfis com proxy configurado. Ele não monitora continuamente cada requisição. Sessões já iniciadas por fora mantêm a configuração original do terminal. O gerenciador não conhece o proxy dessas sessões.

## Solução de problemas

| Sintoma | O que verificar |
| --- | --- |
| O aplicativo não encontra o Node.js | O DMG inclui o Node.js. Se você compilou o aplicativo, confira `node --version` no Terminal. O app procura no `PATH`, nas instalações do asdf, em `/opt/homebrew/bin` e em `/usr/local/bin`. Reinicie o app após instalar. |
| O Playwright está disponível, mas o Firefox não abre | Na raiz do projeto, execute `npm ci` e `npm run firefox` para a versão incluída. Para a versão gerenciada, use **Atualizar** em **Provedores**. |
| As versões disponíveis não aparecem | Confira a conexão com npm, PyPI e GitHub. Se o GitHub limitar as consultas, aguarde a renovação da cota antes de usar **Verificar versões** para o Obscura. |
| A atualização está bloqueada | Pare todos os perfis da integração. O Playwright compartilha o pacote entre Chrome e Firefox. |
| O proxy responde, mas o app bloqueia a abertura | Verifique se o proxy aceita CONNECT para `example.com:443` sem autenticação. Confira a mensagem em **Logs do CLI**. |
| Uma sessão do terminal continua ativa após fechar a janela | Encerre a sessão pelo CLI com o mesmo nome usado na abertura. O processo pode continuar rodando sem uma página. |

## Onde ficam os arquivos

A pasta padrão para novas instalações no Mac é `~/Library/Application Support/Tocanix/`.

| Caminho relativo | Conteúdo |
| --- | --- |
| `profiles.json` | Perfis, idioma, tema e preferência de som, salvos por substituição atômica |
| `data/<id>/<navegador>/` | Dados persistentes de cada combinação de perfil e navegador |
| `providers/<pacote>/current.json` | Seleção da instalação gerenciada |
| `providers/<pacote>/options.txt` | Opções padrão do provedor |
| `providers/<pacote>/slot-<uuid>/` | Arquivos da instalação privada |

### Compatibilidade

O nome do aplicativo passou de Camoufox App para Tocanix. O provedor Camoufox CLI mantém o nome e os comandos próprios. O cliente agora é `tocanix` e o servidor é `tocanix-server`. A configuração SSH também aceita o executável anterior `camoufox-server` da mesma versão.

O cliente e o servidor procuram a biblioteca nesta ordem.

1. O caminho indicado por `TOCANIX_HOME` ou, se ausente, `CAMOUFOX_APP_HOME`.
2. A pasta Tocanix do Mac ou `~/.local/share/tocanix` no Linux, quando já existir.
3. A biblioteca antiga, se existir, em `~/Library/Application Support/Camoufox App/` ou `~/.local/share/camoufox-app`. Os dados continuam no mesmo lugar para preservar referências a caminhos de navegadores e ambientes Python.

Na primeira execução sem biblioteca, o Tocanix cria a pasta nova. Se as duas pastas já existirem, o aplicativo usa a nova sem mesclar os conteúdos.

Para testar outra biblioteca, defina `TOCANIX_HOME` ao iniciar o aplicativo pelo Terminal. Escolha um diretório exclusivo e curto. O app define permissões de acesso restritas ao usuário nessa pasta. A descoberta das sessões externas do Camoufox continua usando os sockets em `/tmp`.

## Referências

- [Uso do Camoufox](https://camoufox.com/python/usage/) e [comandos do camoufox-cli](https://github.com/Bin-Huang/camoufox-cli)
- [GPUI](https://gpui.rs/) e [GPUI Component](https://github.com/longbridge/gpui-component)
- [Estudo de interface do Linear](https://linear.app/now/how-we-redesigned-the-linear-ui) para o alinhamento dos painéis e [Arc](https://arc.net/) para a navegação lateral.
