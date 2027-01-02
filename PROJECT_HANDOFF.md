# PROJECT_HANDOFF — LiMusic Fork

> Documento vivo de continuidade. Atualizar neste mesmo arquivo em cada marco relevante do desenvolvimento. A verdade operacional é o código e o histórico Git verificados no momento da sessão; este documento preserva contexto, decisões, evidências, pendências e método de retomada.

**Última atualização:** 2027-01-01  
 
**Estado operacional verificado nesta retomada**
- Branch: `work/continuity-handoff`.
- Último commit funcional validado: `6ce2d832b7ec7ec5a8373eedbec63b07d0baf691` (Best Part, consulta WEB anônima, modelo e UI normal/Theater).
- PR #1: aberto como Draft contra `dev`; sem merge. Não fazer merge sem aprovação explícita.
- Workflow Checks: `53124608834` — sucesso.
- Workflow Native app: `53124608718` — sucesso, incluindo `cargo fmt --check (native)`, `cargo test (native)` (368 aprovados), Karaoke (86 aprovados), builds Windows x64, import-table, pacote, criação NSIS Setup e smoke de instalação/desinstalação.
- Live YouTube Best Part smoke: sucesso com os IDs conhecidos. Mr. Brightside (`m2zUrruKjDQ`): gráfico 223 s, alvo 58,30 s. Strobe (`9P5gQXslr0`): gráfico 635 s, alvo 402,43 s.
- Setup gerado: artifact `limusic-native-windows-setup`, ID `18396063953`, execução `53124608718`; ZIP SHA-256 `87e10a7cf2ed1159c065b6a4abb811028c184b0af7a1c6a3a44ebe97395c1c63`; Setup extraído com 76.006.487 bytes e SHA-256 `8e795cbc6827585ef7644df882233dae895c498b42a67f3800a60feca0dcc9a1`. O ZIP contém exclusivamente `limusic-native-setup.exe`.
- Smoke do instalador: sucesso. Testou o encerramento apenas do processo do fork (preservando outro processo upstream homônimo), instalação, self-check, desinstalação e preservação dos dados/canaries upstream.
- A CI não substitui validação visual/interativa no Windows físico. O botão Best Part, seu seek real e o layout em ambas as interfaces ainda precisam ser vistos no app instalado.
**Repositório:** https://github.com/mYagoSec/limusic  
**Branch de trabalho inicial:** `work/continuity-handoff`  
**Branch de integração pretendida:** `dev`  
**Base analisada no relatório:** `SimoHypers/limusic` commit `24be2c27201af53db449f5ab83a5c3ff44528b68` (2.0.1, 2026-12-28)

---

## 1. Como retomar em qualquer conversa

Use o prompt global no final deste documento. Ele não determina uma etapa fixa: exige que a sessão descubra o estado real, compare-o com este handoff e escolha a próxima tarefa incompleta.

### Fontes que devem ser lidas

1. **Este arquivo:** `PROJECT_HANDOFF.md` — contexto, decisões, progresso, testes e histórico de continuidade.
2. **Direção mestre:** [`docs/cloud-analysis/PROJECT_DIRECTION_1.md`](docs/cloud-analysis/PROJECT_DIRECTION_1.md) — escopo funcional, arquitetura, contratos, etapas e critérios de aceitação.
3. **Auditoria técnica completa:** [`docs/cloud-analysis/LIMUSIC_ANALISE_TECNICA_1.pdf`](docs/cloud-analysis/LIMUSIC_ANALISE_TECNICA_1.pdf) — 33 páginas, evidências por arquivo/linha, comparação dos quatro projetos, riscos, limitações e validações V1–V11. Ler o PDF diretamente, não apenas este resumo. Se o PDF também estiver anexado à conversa, inspecionar esse anexo. Se a conversa nova não tiver o anexo, abrir o PDF no repositório.
4. **Regras de contribuição do código atual:** `native/AGENTS.md`, `native/README.md`, `native/PARITY.md`, `native/SCREENS.md`; consultar `native/DECISIONS.md` quando a regra exigir o motivo histórico.
5. **Código atual:** sempre inspecionar os arquivos realmente presentes na branch e os commits recentes. Não presumir que os caminhos, linhas, APIs ou conclusões do relatório antigo continuam idênticos.

### Hierarquia de evidências

- Código atual, testes atuais e comportamento reproduzido prevalecem sobre qualquer texto de continuidade.
- O PDF e o Markdown são a especificação técnica inicial e explicam as decisões; não substituem a inspeção do código.
- Este handoff é um mapa e um log, não uma prova de implementação.
- Quando código e documentos divergirem, registrar a divergência aqui, identificar os commits/arquivos envolvidos e atualizar a direção somente após entender o impacto. Não corrigir silenciosamente o escopo.
- Distinguir sempre: **confirmado no código**, **testado em execução**, **inferido**, **proposto** e **pendente de validação**.

---

## 2. Visão do produto

Criar um fork desktop nativo do cliente de YouTube Music, baseado no LiMusic, com acabamento visual inspirado em Apple Music e Cider, preservando leveza, estabilidade e todas as capacidades existentes.

**Prioridade absoluta em conflitos:**
1. Correção e continuidade da reprodução de áudio.
2. Correção do conteúdo e da identidade de faixas/artistas exibidos.
3. Desempenho, memória, GPU e responsividade.
4. Aparência e animações.

Nenhum efeito, vídeo, imagem ou material visual pode prejudicar áudio, busca, fila, scrobbling, biblioteca ou estabilidade.

### Objetivos funcionais

- Animated Artwork com fallback estático e fontes em cascata.
- Artist Hero Video independente do Animated Artwork.
- Fotos promocionais de artistas corretas e em alta resolução.
- Artist Logo/Wordmark somente quando a identidade estiver confirmada.
- Best Part baseado no heatmap “Mais repetidos” do YouTube.
- Glass UI inspirada em Apple Music/Cider, implementada respeitando as capacidades reais do GPUI.
- Preservar integralmente as funcionalidades já existentes no LiMusic.

### Limites obrigatórios de escopo

- LiMusic é a base: **não reescrever o aplicativo**, não trocar Rust, GPUI ou libmpv.
- YouTube Music continua sendo a única fonte de busca, metadados e reprodução.
- BitChord e LastWave são referências de lógica e comportamento, não bases para portar interfaces egui, Svelte ou Compose.
- Last.fm e ListenBrainz já existem: preservar, testar e não recriar.
- O envio de Now Playing aos serviços continua; não criar uma nova tela/página/painel Now Playing no estilo do BitChord.
- Spotify é opcional, desligado por padrão e limitado a Canvas. A importação de playlists Spotify existente permanece sem ampliação.
- Tidal é apenas provedor de capa animada: sem login, reprodução, biblioteca, playlists ou navegação.
- Não adicionar SoundCloud ou outras plataformas.
- Não confundir Artist Hero Video com Animated Artwork; foto promocional com avatar; logo com wordmark ou assinatura.
- Não copiar defeitos documentados em LastWave/BitChord.
- Não introduzir dependências pesadas sem justificativa técnica e aprovação quando a mudança for relevante.

---

### Plataforma e formato de distribuição (decisão do responsável)

- **Somente Windows 10/11 x64.** Não planejar nem solicitar builds, testes, instaladores ou validações para macOS ou Linux.
- **Único entregável: Setup NSIS `.exe`.** Não produzir nem entregar ZIP portátil, AppImage, `.deb` ou `.rpm`.
- O GitHub pode armazenar artifacts em um contêiner ZIP interno; o assistente deve extraí-lo e entregar somente o executável Setup ao responsável.
- O pipeline deve testar, compilar, validar DLLs e empacotar o Setup para Windows. Um runner Linux usado somente como ferramenta de empacotamento não é um produto Linux; preferir runner Windows quando viável.
- O assistente deve iniciar verificações por commits significativos da PR quando a integração não oferecer dispatch. Não criar commits vazios ou artificiais apenas para iniciar CI.


## 3. Funcionalidades existentes que precisam ser preservadas

A auditoria identificou no LiMusic original, entre outras:

- Reprodução com decks mpv, gapless, crossfade, normalização, EQ, tempo/tom/reverb, rádio, automix, shuffle, podcasts, lives, arquivos locais, seleção de saída e timer.
- Clipes musicais, alternância Song/Video, modo teatro e luz ambiente.
- Fila, contas, biblioteca, playlists, uploads, pastas, histórico, estatísticas e backup.
- Letras sincronizadas, múltiplas fontes, editor e karaokê.
- Listen Together, dispositivos vinculados, Discord, Last.fm e ListenBrainz.
- Importação de playlists do Spotify por link/exportação/CSV, sem login.
- Mini player, bandeja, atalhos, teclas multimídia, zoom, idiomas e temas, incluindo Material You.

A lista acima vem da auditoria da base 2.0.1; validar cada caminho no commit em trabalho antes de modificá-lo.

---

## 4. Arquitetura de referência

Separação obrigatória de responsabilidades:

- **`crates/core`:** rede, identidade, regras de correspondência, provedores, cache, persistência, geração, eventos e regras de negócio.
- **`crates/innertube`:** transporte/modelos do YouTube; não conhece UI nem sistema operacional.
- **`crates/player`:** libmpv, decks, áudio e origens de quadros/reprodução.
- **`native/`:** janela GPUI, páginas e controles; pede e desenha, não duplica lógica da engine.

Reutilizar antes de criar: cliente HTTP compartilhado, runtime Tokio, Db, cache de capas, sistema de movimento, luz ambiente e textura dinâmica, conforme o código vigente.

### Vídeo decorativo / LoopPlayer

A auditoria encontrou que `VideoFrames` no commit de referência depende de `Arc<Decks>` e do deck de áudio. O vídeo musical atual compartilha o relógio da faixa. Portanto, não conectar capas animadas ou Hero Video ao objeto que já toca música.

Direção técnica:
- Criar um consumidor/reprodutor separado, mudo e em loop, com sua própria instância mpv e thread.
- Arquivo local como origem de reprodução; mpv não deve abrir streams remotos para o loop.
- Nunca fazer consultas síncronas a mpv na thread de eventos/UI.
- Um único vídeo decorativo ativo no aplicativo inteiro, arbitrado centralmente.
- O clipe musical atual tem prioridade sobre Animated Artwork; arte animada tem prioridade sobre Hero/álbum conforme regras da direção.
- Pausar quando música estiver pausada, janela minimizada/oculta, view fora da área visível, Reduce Motion ou modo de desempenho.
- Parar imediatamente o trabalho de vídeo ao perder prioridade; liberar contexto/recursos após o período de graça especificado no plano.
- Capa/foto estática deve aparecer imediatamente e continuar como fallback sempre.
- Qualquer falha visual não pode afetar o áudio.

### Provedores de Animated Artwork

Ordem automática proposta: **Apple → Tidal → Community → Spotify**, sendo Spotify consultado somente quando habilitado e conectado. Preferência do usuário pode mover uma fonte para a frente; não apagar/repetir cache ao mudar a ordem.

Correspondência rigorosa:
- Normalização Unicode NFD, sem acentos, minúsculas, letras/números de qualquer alfabeto e espaços normalizados.
- Artista principal precisa aparecer como crédito completo, não substring.
- Título precisa corresponder; Live/Remix/Acoustic/Sped up representam gravações diferentes.
- Álbum normalizado sem apagar identidade de versões (ex.: Taylor's Version).
- Single só pode usar clipe do álbum quando a gravação for a mesma.
- Se ambas as durações existirem, aceitar diferença máxima de `max(5 s, 5%)`.
- Sem álbum conhecido, aceitar apenas correspondência de faixa com título, artista e duração confirmados.
- Descartar compilações.
- Incrementar versão do matcher quando regras de correspondência mudarem.

### Regra de cache: erro não é ausência

Nunca persistir falha de rede, timeout, 5xx ou bloqueio temporário como `miss`.

- `hit`: resultado válido, validade proposta de 30 dias.
- `miss`: resposta válida sem correspondência, validade proposta de 3 dias (Community: 24 h).
- Rede/timeout/5xx: memória temporária, nova tentativa após intervalo de backoff.
- 429: respeitar Retry-After e pausar o provedor.
- 401/403: renovar credencial/token uma vez quando aplicável; depois pausar o provedor pelo prazo definido.
- Guardar resultado por provedor para que mudar preferência não apague buscas válidas.
- Chaves “em andamento” sempre precisam ser removidas também em cancelamento/erro (guard/Drop).
- Downloads devem ser escritos em `.part`, validados e renomeados atomicamente.

### Best Part

- A origem é o heatmap “Mais repetidos” do YouTube, não reconhecimento de refrão.
- O heatmap vem de requisição anônima do cliente WEB do YouTube; o `next` atual do YouTube Music não o fornece.
- Adotar cálculo do BitChord; o cálculo do LastWave pode inventar picos em curvas sem destaque.
- Alvo: início do bloco de pico menos 0,8 s.
- Respeitar as regras de validade da direção: pico real, duração compatível `max(5 s, 5%)`, alvo mínimo e distância do fim; não mostrar para podcast/live.
- Cache indexado por `video_id`; trocar Song/Video muda identidade e invalida resultado anterior.
- Seek via `AppState::user_seek`, sem contar tempo pulado para scrobbling.
- O botão deve ficar ancorado no próprio Play/Pause, não no centro da fileira, do cartão ou da janela; não deslocar controles.
- Sem dados ou com divergência, o botão simplesmente não aparece.

### Artistas

- `channel_id` do YouTube Music é a identidade local primária.
- Confirmar candidato da Apple/iTunes com músicas do artista, inclusive quando houver um único candidato; homônimo não confirmado significa não exibir mídia.
- Hero Video, foto promocional, avatar e logo são categorias diferentes.
- Banner do YouTube Music é a principal foto promocional atual; avatar nunca deve ser esticado como banner.
- Apple Music `og:image` é fonte secundária de foto, depois de identidade confirmada.
- Logo/wordmark proposto: canal → MusicBrainz → MBID confirmado → fanart.tv. Cobertura, termos e chave precisam ser validados.
- Assinatura manuscrita do BitChord não é logo e fica fora do plano inicial.
- Na dúvida, manter nome em texto ou imagem estática correta; não mostrar identidade duvidosa.

### Glass UI

Estratégia em níveis:
1. Vidro derivado da arte já desfocada, reutilizando a imagem/ambiente existente; tinta, contorno, sombra e contraste.
2. Vidro de janela opcional (Mica no Windows 11 ou compositor).
3. Blur real por elemento experimental, só se aprovado e depois de implementar/testar renderizadores wgpu, DirectX e Metal.

GPUI do commit auditado não possui blur por elemento. Não prometer nem simular esse recurso com efeito que redesenhe toda a página. Manter contraste mínimo proposto de 4,5:1 para texto e 3:1 para ícones.

---

## 5. Desempenho, riscos e validações

Metas de desempenho no PDF/Direction são **propostas, não resultados medidos**. Confirmar na máquina de referência antes de tratá-las como limites definitivos.

Propostas relevantes:
- Animações desligadas: nenhuma diferença mensurável para a baseline.
- Capa animada 720 px: até +80 MB RAM e +10% de um núcleo (total do processo, meta proposta).
- Após fechar vídeo: voltar a até 20 MB da baseline em 60 s.
- Hover/scroll: meta do projeto de cerca de 4–5 ms por frame.
- Um decodificador decorativo; até dois pedidos simultâneos de artwork.
- Cache em disco de clipes separado de `audio-cache`; limite proposto 256 MB, arquivo individual até 24 MB.
- Modo de desempenho desliga vídeo decorativo, vidro e luz em movimento.

Medições anteriores do projeto registradas no PDF (GTX 1060) incluem custo expressivo do vídeo 720p e memória adicional de GPU; são dados do projeto original, não medições deste fork nem do PC de teste.

### Validações pendentes identificadas no PDF

- **V1:** CPU/RAM/GPU do LoopPlayer nas quatro combinações de renderização no Windows; bloqueia Animated Artwork.
- **V2:** loop mpv sem salto ou quadro preto; bloqueia Animated Artwork.
- **V3:** página continua em cache com Hero Video por baixo.
- **V4:** endpoint Tidal: videoCover, duration, regiões e resoluções.
- **V5:** token Apple e editorialVideo.
- **V6:** wideVideoArtwork na página do artista.
- **V7:** tamanhos maiores do banner YouTube Music e og:image Apple.
- **V8:** relação de canais no MusicBrainz, cobertura e termos do fanart.tv.
- **V9:** presença do heatmap em 50 faixas, incluindo áudio e vídeo.
- **V10:** login Spotify por WebView nos sistemas suportados.
- **V11:** clipe musical atual no Windows/macOS; o próprio PARITY do upstream marcava esse caminho como ainda não executado pelo projeto.

Não marcar validações como concluídas apenas por inspeção estática. Registrar método, ambiente, evidência e resultado.

### Regressão de áudio obrigatória em mudanças de player/core

- 50 faixas seguidas com gapless, sem intervalo ou estalo novo.
- Crossfade ligado, inclusive com clipe musical.
- Seek para frente, para trás, além do buffer e em sequência rápida.
- Pular 20 faixas rapidamente.
- Trocar saída de áudio; suspender e retomar.
- Rede cair e voltar durante a faixa.
- Ao vivo, podcast, arquivo local, velocidade e tom alterados.

### Regressão de scrobbling

- Now Playing uma vez no início; reenviar quando álbum chega.
- Scrobble por tempo realmente ouvido, sem contar seek.
- Faixa conhecida com menos de 30 s não deve ser enviada.
- Best Part não conta trecho pulado.
- Song/Video não duplica; repetir conta novamente.
- Fila restaurada não anuncia.
- Last.fm fora do ar não afeta ListenBrainz nem reprodução.
- Preservar regras, prévia e ordem de resolução de metadados.

### Outras regressões

- Player novo/clássico, tabulado/não tabulado, teatro e mini player.
- Janela mínima 640×620, fullscreen, zoom, Reduce Motion, teclado, toque/caneta.
- Listen Together/dispositivo vinculado: nenhuma URL de clipe decorativo deve trafegar entre participantes.
- Banco real 2.0.1, backup/restore e retorno à versão anterior sem perda.
- Backup não contém cookies, tokens ou caches novos; “Limpar caches” remove clipes/resoluções, não preferências.

---

## 6. Estado inicial verificado do repositório

### Branches e divergência

Na inspeção de 2026-12-29:
- `SimoHypers/limusic` `master` (base auditada): `24be2c27201af53db449f5ab83a5c3ff44528b68`.
- Fork `mYagoSec/limusic` `dev`: `f14ef08d73903773c24201fc33b92e74f36899e8`, alinhada ao upstream `dev` que foi consultado.
- Fork `master`: `29f4d183f3916ba903b928ebb5916711346af27a`, contendo commit de documentos cujo pai é a base auditada master.
- Comparação fork `master...dev`: divergente, 68 commits à frente em dev, 1 commit exclusivo em master e 139 arquivos com diferenças. Portanto, não tratar `master` como branch de integração nem copiar a auditoria antiga diretamente para o código novo sem comparar.

### Branch de trabalho criada

- **`work/continuity-handoff`** criada a partir da ponta de `dev` `f14ef08d73903773c24201fc33b92e74f36899e8`.
- A branch de trabalho é isolada; não editar `dev` diretamente.
- PR #1 está aberto em modo **draft**, de `work/continuity-handoff` para `dev`: https://github.com/mYagoSec/limusic/pull/1. É apenas para revisão/CI; não fazer merge sem aprovação do responsável.
- O conteúdo original de `PROJECT_DIRECTION_1.md` foi copiado para `docs/cloud-analysis/PROJECT_DIRECTION_1.md` na branch de trabalho.
- O PDF original está em `docs/cloud-analysis/LIMUSIC_ANALISE_TECNICA_1.pdf`; o blob original foi mantido sem reserialização.

### Código e isolamento do fork efetivamente implementados na branch de trabalho

- `native/src/main.rs`: `APP_NAME = "Limusic"` permanece provisório; `APP_IDENTIFIER = "com.myagosec.limusic"` é o identificador técnico separado; `APP_ID = "limusic-myagosec"` identifica a integração Linux. `data_dir()` e `config_dir()` usam diretórios separados por esse identificador. Linux D-Bus, Windows single-instance e socket macOS usam nomes próprios. O fork cria os diretórios de dados/config com permissões privadas em Unix.
- `native/src/main.rs`: Last.fm inicializa a partir do `config_dir()` próprio; não consulta `lastfm.keys` do app upstream. A chamada de espera pelo handoff clássico e o módulo `takeover` foram removidos.
- `native/src/update.rs`: updater fail-closed. `LIMUSIC_FORK_UPDATE_MANIFEST` e `LIMUSIC_FORK_UPDATE_PUBKEY` precisam existir no build; sem ambos, `check()` retorna sem rede. Release notes/URLs usam o fork. `CLASSIC_HANDOFF_ENABLED = false`; `classic()` não instala o aplicativo original.
- `native/src/ui/updates.rs` e `native/src/ui/settings/about.rs`: não agendam nem exibem controles de atualização enquanto não houver canal próprio. A ação de retorno ao app clássico também está bloqueada.
- `native/src/takeover.rs` e `native/packaging/windows/test-takeover.ps1` foram removidos. O job de CI que baixava e testava a desinstalação do app clássico também foi removido de `.github/workflows/native.yml`.
- `native/src/autostart.rs`: usa entrada `limusic-myagosec`; a entrada de login upstream não é reutilizada nem reescrita.
- `native/src/notify.rs`: AppUserModelID/identidade de notificação Windows/macOS usa `APP_IDENTIFIER`. `native/src/appicon.rs` usa `APP_ID` para os ícones/desktop Linux.
- `crates/core/src/listenbrainz.rs`: User-Agent identifica `mYagoSec/limusic`. `crates/core/src/discord.rs`: Application ID do Discord é opcional, vindo de `LIMUSIC_FORK_DISCORD_APP_ID`; não reutiliza o ID do upstream. Rich Presence fica desativado até um ID próprio ser configurado.
- `crates/core/src/listentogether/invite.rs` e `native/src/front.rs`: o fork usa `limusic-myagosec://`; o parser também aceita `limusic://` quando o usuário cola manualmente um link legado, mas os instaladores do fork não registram nem substituem o scheme antigo.
- Windows: `native/packaging/windows/installer.nsi` usa pasta `%LOCALAPPDATA%/Programs/Limusic mYagoSec`, atalho `Limusic (mYagoSec)`, chave de desinstalação `LimusicMyagoSec` e protocolo `limusic-myagosec`. A desinstalação remove o URI handler apenas se ainda aponta para o executável do fork.
- macOS: `native/packaging/macos/Info.plist` usa bundle ID/URL ID `com.myagosec.limusic` e scheme `limusic-myagosec`; `bundle.sh` cria `Limusic-mYagoSec.app` e valida esse caminho.
- Linux: pacote `limusic-myagosec`, libdir `/usr/lib/limusic-myagosec`, comando `limusic-myagosec`, desktop ID/ícone/WM class `limusic-myagosec`, URI scheme `limusic-myagosec`. Não há `Conflicts`, `Replaces` ou `Obsoletes` sobre o pacote upstream. AppImage usa seu próprio `.desktop` e `.DirIcon` com o novo ID.
- `native/src/ui/settings/about.rs`: remove links ao Discord e Ko-fi do mantenedor upstream; o bug report aponta para `mYagoSec/limusic/issues`.
- `native/src/ui/carry.rs`: automatic import from the old Tauri WebView profile is disabled. One-time, non-destructive import of supported settings, saved library, pins, shortcuts and recent searches requires `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1`; the old profile remains read-only and existing fork settings win.
- `README.md` e `native/README.md`: downloads/issues/discussions apontam para o fork; documentam o perfil separado, ausência de release validado e atualizações manuais enquanto o updater estiver fechado. O README da raiz identifica os serviços ainda upstream (como Limusic Lyrics).
- O empacotador Linux usa um nome de mantenedor sem fingir um endereço de e-mail; o asset referenciado para o badge opcional do Discord foi confirmado no repositório.
- `native/PARITY.md`: adiciona overlay para as validações do fork, mantendo instalação side-by-side, protocol, autostart e execução como pendentes.
- `native/DECISIONS.md`: registra F11–F13 (identidade técnica separada, não takeover e não reutilizar destinos/credenciais upstream).
- `.github/workflows/checks.yml`, `.github/workflows/native.yml` e `.github/workflows/native-macos.yml`: incluem push em `work/**`; os três podem ser iniciados manualmente via `workflow_dispatch`.

### Limitações e divergências conhecidas

- O nome visível continua `Limusic`; `com.myagosec.limusic` e `limusic-myagosec` são identificadores técnicos provisórios e reversíveis, não uma decisão de branding.
- O criador de links de Listen Together ainda gera URL HTTPS sob `limusic.app`, e a página web upstream abre `limusic://`. O fork não controla `limusic.app`; links novos não serão encaminhados automaticamente ao novo scheme até existir uma landing page/domínio do fork. Não distribuir convites do fork antes disso.
- O `README` ainda aponta explicitamente para o upstream onde descreve a origem do fork, o app Android upstream e o serviço Limusic Lyrics upstream. Esses vínculos estão identificados como upstream, não como serviço nosso.
- Last.fm usa o diretório/config/env do fork, mas ainda não há credenciais próprias configuradas no workflow/build. Discord Rich Presence segue desligado sem `LIMUSIC_FORK_DISCORD_APP_ID`.
- A leitura do antigo perfil Tauri foi bloqueada por padrão; a importação de preferências e itens pessoais exige `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1`.
- O updater permanece intencionalmente desativado. É necessário criar chave de assinatura do fork, manifestos/release workflow próprios e fornecer as variáveis de build antes de reabilitá-lo.
- O PDF/Direction definem validações do produto, mas nenhum dos novos instaladores, bundles ou pacotes foi compilado/executado nesta sessão.

### Instruções locais do projeto nativo já consultadas

`native/AGENTS.md` requer, entre outras coisas:
- Ler `native/README.md`, `native/PARITY.md` e o `native/SCREENS.md` inteiro antes de mudanças de UI.
- Não inventar APIs GPUI; versões são fixas e vendorizadas; procurar símbolos no código vendorizado.
- Não adicionar/trocar dependências como parte de outra tarefa.
- Lógica de engine fica em `crates/core`, não em `native/`.
- Não reformatar arquivos não modificados.
- Não fazer requisições YouTube repetitivas para teste; se surgir “Sign in to confirm you're not a bot”, parar requisições live.
- Antes de declarar concluído: `cargo fmt --check` e `cargo test` dentro de `native/`; se mudar crates, também `cargo test -p limusic-core` na raiz; executar/inspecionar o app e testar layouts aplicáveis.

### Lacunas do fork que continuam abertas

- Nome/branding visível ainda não foi decidido. O identificador técnico `com.myagosec.limusic` e o scheme `limusic-myagosec` foram adotados temporariamente para isolar o fork; não renomear sem decisão.
- Atualizador próprio ainda não tem manifesto/chave de assinatura e permanece desabilitado por padrão.
- Credenciais Last.fm próprias e `LIMUSIC_FORK_DISCORD_APP_ID` não estão configuradas. Não copiar credenciais do upstream.
- O site/landing page de convites ainda é upstream (`limusic.app`) e não encaminha para `limusic-myagosec://`; decidir domínio/host do fork antes de distribuir convites.
- Validar Windows setup/install/uninstall e execução ao lado do upstream; validar macOS bundle; validar AppImage/.deb/.rpm e autostart no Linux.
- GitHub Actions não executou workflows na branch apesar de workflows com estado `active` e triggers `work/**`; a razão não está confirmada. O status do commit não tem checks e permanece `pending`.
- Não há baseline de CPU/RAM/GPU nem teste funcional no Windows. Máquina de referência indicada: Ryzen 5 2400G, RTX 2060, 16 GB RAM 2400 MHz, Windows 10. Não recomendar compra de hardware.
- Distribuição pública de provedores com endpoints não oficiais requer avaliação de termos/licenças/privacidade.

---

## 7. Ordem de implementação definida pela direção

Ordem recomendada no documento mestre: **Etapa 0 → Etapa 1 → Etapa 6 → Etapa 2 → Etapa 4 → Etapa 3 → Etapa 5 → Etapa 7 → Etapa 8**.

| Etapa | Escopo | Condição de conclusão |
|---|---|---|
| 0 | Identidade segura do fork, perfis isolados, updater desativado até manifesto próprio, credenciais próprias, baseline | Fork e original abrem juntos com dados distintos; updater nunca chama upstream; testes e baseline registrados |
| 1 | Fundação: testes Scrobbler, abstração de frames, LoopPlayer isolado, ClipView/Arbiter, modelos/cache/config | Vídeo local estável, 100 trocas sem vazamento; clipe musical/crossfade/teatro sem regressão |
| 6 | Best Part | Parser/cálculo corretos, sem falsos positivos, seek e alinhamento nos critérios da direção |
| 2 | Animated Artwork Apple/Tidal/Community e Spotify opcional | Zero arte errada em amostra de 50; fallback estático; sem consultas duplicadas ou impacto na música |
| 4 | Foto promocional | Banner correto, resolução adequada, avatar não esticado |
| 3 | Artist Hero Video | Identidade confirmada, página em cache, vídeo pausa e cancela corretamente |
| 5 | Logo/wordmark | Só MBID confirmado, cobertura/termos validados; texto como fallback acessível |
| 7 | Glass UI | Contraste, performance e temas preservados |
| 8 | Testes finais | Regressão completa, sessão longa e comparação de baseline |

Não avançar quando dependência ou critério da etapa estiver aberto. Etapas podem ser reordenadas apenas com justificativa registrada e sem ignorar dependências/validações.

---

## 8. Decisões pendentes do responsável

Perguntar somente quando forem realmente bloqueadoras; não repetir decisões já respondidas.

1. Nome/branding visível do aplicativo (o identificador técnico já está provisoriamente separado; o texto do produto continua `Limusic`).
2. Domínio/landing page própria para os links HTTPS de Listen Together, caso o fork vá distribuir essa funcionalidade.
3. Se/como registrar uma Discord Application para habilitar Rich Presence no fork.
4. Credenciais/manifesto/chave de assinatura próprios antes de reabilitar o updater.
5. Condições exatas da baseline de desempenho e testes no Windows.

---

## 9. Log de continuidade

### 2026-12-29 — Continuidade global e isolamento inicial da Etapa 0

**Feito**
- PDF técnico de 33 páginas e `PROJECT_DIRECTION_1.md` lidos; cópias originais estão na branch em `docs/cloud-analysis/`.
- `PROJECT_HANDOFF.md` criado como log/documento global de continuidade, com prompt reutilizável para qualquer sessão.
- Detectada divergência entre o commit auditado `master` (2.0.1) e `dev`; branch de trabalho criada da ponta de `dev`, sem editar `dev` diretamente.
- PR #1 está aberto em draft para `dev`: https://github.com/mYagoSec/limusic/pull/1. Não mesclar sem aprovação.
- Atualizador fail-closed; sem manifest/key próprios não faz pedidos nem mostra controles. A transição para o app original foi desabilitada.
- Removida a rotina de takeover do Windows que desinstalava o app clássico e reescrevia atalhos; removido seu teste e job de CI.
- Perfil/config, single instance, notifications e autostart usam identificadores separados do upstream.
- Windows, macOS e Linux receberam identificadores de instalação, pacote, bundle, desktop, ícone e protocolo específicos do fork.
- Listen Together usa `limusic-myagosec://`; parser mantém compatibilidade para link `limusic://` colado manualmente. A landing page HTTPS do upstream ainda é um bloqueio para compartilhar convites.
- Discord Rich Presence está sem ID upstream e desativado até existir ID do fork. Last.fm lê config isolada; credenciais ainda não configuradas.
- A migração do Tauri WebView antigo exige `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1`; no padrão, nenhum conteúdo do perfil upstream é lido.
- README raiz, README nativo, About, PARITY e DECISIONS atualizados para refletir o fork e os limites reais.
- PR #1 atualizado para refletir o escopo completo; HEAD do PR acompanha a branch de trabalho.

**Estado Git no último registro**
- Branch: `work/continuity-handoff`.
- HEAD de código/documentação confirmado antes desta atualização do handoff: `4c4b45b501b1d66a20562eec9df99e0204aa453c`. A atualização deste próprio handoff cria o commit seguinte; confirmar o HEAD novamente ao retomar.
- Comparação com `dev`: 54 commits à frente, 0 atrás; 29 arquivos modificados/adicionados/removidos.
- PR #1: open, draft, base `dev`, sem merge; head acompanha a branch de trabalho.
- Workflows: [Checks](https://github.com/mYagoSec/limusic/actions/workflows/checks.yml), [Native app Linux/Windows](https://github.com/mYagoSec/limusic/actions/workflows/native.yml) e [Native app macOS](https://github.com/mYagoSec/limusic/actions/workflows/native-macos.yml). Todos incluem `workflow_dispatch`; se não houver run automático, o responsável pode usar `Run workflow` e selecionar `work/continuity-handoff`.

**Não feito / não alegar**
- Não foi possível clonar o repositório neste runtime; nenhum `cargo fmt`, `cargo test`, build, makensis, package script, execução de app ou teste visual foi executado.
- GitHub Actions `checks.yml`, `native.yml` e `native-macos.yml` aparecem como `active`; os três têm `workflow_dispatch` e também observam `work/**`. Apesar disso, `actions/runs` retorna 0 runs. O commit tem status `pending` e nenhum check publicado. A causa não foi confirmada.
- Nenhuma medição de CPU/RAM/GPU foi feita.
- Nenhum teste side-by-side no Windows/macOS/Linux foi executado.
- Nenhum endpoint Apple/Tidal/Spotify/MusicBrainz/fanart.tv foi validado ao vivo nesta rodada.

**Próximo passo dinâmico**
- Confirmar o HEAD e reler o código de todos os arquivos empacotadores, updater, perfil, instância, autostart e invite parser.
- Conseguir validação real: abrir os links de Actions acima, selecionar `work/continuity-handoff` e acionar `Run workflow` para Checks, Native app e Native app macOS. Se os controles não estiverem disponíveis, verificar as permissões/ativação de Actions no fork. Alternativamente, executar localmente em clone da branch. Não alegar CI verde enquanto não houver run.
- Quando os build/tests passarem, testar instalador Windows ao lado do upstream e confirmar que uninstall não afeta o app original; depois validar macOS/Linux.
- Resolver a landing page HTTPS para convites antes de divulgar Listen Together do fork.
- Continuar Etapa 0. Só começar a fundação/LoopPlayer após baseline e regressões de reprodução estarem estabelecidas.

---


### 2026-12-29 — Perfil antigo: migração agora opt-in

**Feito**
- `native/src/ui/carry.rs`: o fallback que lê `WebKit/com.limusic.desktop` no macOS e o localstorage legado no Linux exige agora `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1`.
- O caminho legado é calculado como sibling do perfil do fork (`com.limusic.desktop`), mas só é consultado após opt-in explícito.
- A importação é não destrutiva: leva preferências e dados pessoais suportados ao DB do fork; não copia credenciais, contas nem o banco SQLite do upstream; configurações já existentes no fork prevalecem.
- Adicionados testes unitários para o cálculo do diretório legado e para a regra de opt-in.
- `native/README.md`, `native/PARITY.md`, `native/DECISIONS.md` e este handoff documentam o comportamento.

**Não feito / não alegar**
- Os novos testes não foram executados; CI continua sem runs e nenhum build/format/test foi confirmado.
- Não testar a migração em dados reais antes de existir um build confiável; usar um perfil e dados de teste.

**Próximo passo**
- Validar compilação e testes no Actions ou num clone local. Depois testar perfil side-by-side em Windows e Linux/macOS; manter a migração desativada como padrão.

### 2026-12-29 — Auditoria estática pós-isolamento da Etapa 0

**Estado remoto confirmado antes deste registro**
- Branch `work/continuity-handoff`, HEAD `318e23164d7b01807a7e93ba9f729c514a01463d`.
- Comparação com `dev`: 55 commits à frente, 0 atrás; 29 arquivos alterados.
- PR #1 continua aberto, em draft, base `dev`, sem merge.
- O status do commit não publica checks. Depois do commit de auditoria `9353e62c70f0f886e78160fb2f308a965a8ef021`, a consulta de execuções por `push` no SHA e a listagem de runs da branch continuaram retornando zero. Os três workflows contêm gatilhos para `work/**` e `workflow_dispatch`, mas nenhum deles foi iniciado; o conector disponível não expõe uma ação de dispatch.

**Revisão retomada**
- Reabertos `native/AGENTS.md`, `native/README.md`, `native/PARITY.md`, `native/SCREENS.md`, `native/DECISIONS.md` e `docs/cloud-analysis/PROJECT_DIRECTION_1.md`; o código foi conferido contra as decisões e os critérios, sem confiar apenas neste log.
- `native/src/main.rs`: perfil e configuração são namespaced por `com.myagosec.limusic`; criação das pastas e permissões Unix 0700; Last.fm inicializa usando o diretório de configuração do fork.
- `native/src/ui/carry.rs`: o caminho do perfil Tauri antigo só é consultado quando `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS` vale exatamente `1`; backup de preferências já restaurado no DB do fork continua permitido; não copia contas, credenciais ou o SQLite upstream; o leitor herdado não oferece importação WebView2 no Windows.
- `native/src/update.rs` e `native/src/ui/updates.rs`: o updater só é habilitado quando manifesto e chave do fork existem no build; sem ambos, a inicialização não agenda verificações. Já existe teste unitário para a regra fail-closed e para as quatro combinações de configuração.
- Empacotadores Windows, macOS e Linux foram reabertos: nomes/pastas/IDs e protocolo do fork são distintos; o desinstalador NSIS só apaga seu próprio handler quando ele ainda aponta para o executável do fork. A análise continua estática.
- `crates/core/src/listentogether/invite.rs` ainda monta links HTTPS em `limusic.app`, domínio/landing page upstream. O parser aceita o esquema antigo quando o usuário cola o link, mas o fork registra somente `limusic-myagosec://`. A funcionalidade de convite distribuída permanece bloqueada até existir landing page/domínio controlado pelo fork.

**Pequena correção documental**
- `native/README.md` repetia duas vezes a explicação da importação opt-in. O texto foi consolidado em uma única instrução, explicitando que o DB SQLite upstream também não é copiado.

**Não feito / não alegar**
- Nenhum comando `cargo fmt`, `cargo test`, build, empacotamento ou execução do app foi rodado. Nenhum teste de instalação lado a lado nem baseline foi realizado.
- Não considerar a Etapa 0 concluída; não começar LoopPlayer/Etapa 1.
- Não mesclar o PR sem aprovação explícita.

**Próximo ponto**
- Verificar, pela interface do GitHub, se Actions está habilitado para este fork e disparar `Checks`, `Native app` e `Native app (macOS)` com `Run workflow` selecionando `work/continuity-handoff`; a API confirmou que o push `9353e62` não criou runs. A causa exata permanece desconhecida. Alternativamente, executar os comandos de `native/README.md` em clone local.
- Se houver runs, examinar cada job/log e corrigir falhas concretas antes de qualquer avanço para a Etapa 1.

---

### 2026-12-29 — Escopo confirmado: Windows x64 e Setup.exe

**Decisão do responsável**
- O fork é exclusivamente Windows 10/11 x64. O único entregável é o instalador NSIS Setup `.exe`.
- Não solicitar nem executar validações de macOS/Linux; não gerar ZIP portátil, AppImage, `.deb` ou `.rpm`.
- O GitHub pode armazenar artifacts em ZIP internamente; o assistente deve extrair e entregar somente o executável Setup.
- O responsável iniciou manualmente a execução `Native app` (run `52526240190`). Na última consulta, o job Windows continuava em `cargo test (native)`; o job Linux falhou apenas em `cargo fmt --check` por formatação e não é um alvo de produto.
- A alteração de socket macOS e a decisão F15 adicionadas na continuação anterior foram revertidas por estarem fora do escopo. Não gastar novas sessões com código ou builds macOS.

**Ajuste de CI**
- `.github/workflows/native.yml` foi limitado ao job Windows x64 + Setup NSIS. A verificação de formatação foi movida para o próprio job Windows.
- `native-macos.yml` deixa de iniciar em pushes e PRs normais desta branch.
- A validação relevante é: formatação, testes nativos Windows, build do app e helper, import-table check, Setup.exe, instalação lado a lado com upstream, execução/playback e uninstall seguro.

**Não feito / não alegar**
- A execução Windows iniciada pelo responsável ainda não havia terminado na última consulta; não há Setup validado.
- Não houve instalação ou execução real do instalador. Não mesclar PR sem autorização.

**Regra operacional**
- O assistente não deve pedir que o responsável clique manualmente em workflows quando puder iniciar a execução por um push legítimo de uma alteração de trabalho. Não criar commits vazios/artificiais. Solicitar ao responsável apenas testes locais ou decisões que dependam dele.

---

### 2026-12-29 — Windows root checks green; native Setup pipeline awaiting formatting correction

**CI evidence on commit `38f030a4e71e626a428b55d248d57002d4a60e9b`**
- `Checks` run `52531887155` completed successfully on `windows-latest`: Windows libmpv import-library setup, `cargo fmt --all --check`, bot scripts, `cargo test --all` and `cargo clippy` all succeeded.
- `Native app` run `52531887156` stopped at `cargo fmt --check (native)` before compiling the native app. Rustfmt reported one extra blank line between `mod vocals;` and the `KARAOKE` constant doc comment in `native/src/ui/settings/mod.rs`.
- Since the native workflow stopped at formatting, the NSIS Setup build and install/uninstall smoke job were skipped. No Setup artifact exists from that run.

**Correction in this commit**
- Remove the extra blank line identified by the Windows rustfmt run.
- Remove inherited Linux/macOS app build, packaging, karaoke test and release workflows, including the obsolete classic Windows release workflow. The only product CI workflows retained are `checks.yml` and the Windows-only `native.yml`.
- Remove the unused `workflow_call` entry from `native.yml`; no multi-platform release workflow will call it.
- Correct root and native READMEs to state the Windows 10/11 x64 target and Setup `.exe` only, and clarify that the old cross-platform parity matrix is historical upstream context.

**Not done / not claimed**
- The native application has not yet compiled on this branch after the Discord URL reference fix.
- The NSIS installer and Windows install/uninstall canary test have not yet run.
- No interactive UI, authentication, audio/video playback, long-session or side-by-side test has been performed on the owner's PC.

**Next**
- Re-run both PR workflows after this commit. Confirm the native Windows test/build, NSIS Setup creation and `windows-installer-smoke` result, and check the root workspace tests again after workflow cleanup.
- Only after those jobs pass, extract and provide `limusic-native-setup.exe`; never distribute a portable ZIP or another OS package.
- Keep PR #1 in draft and do not merge without explicit approval.

---
### 2026-12-29 — Windows build succeeded; NSIS step exposed CRLF version-parser bug

**CI evidence**
- Native run: https://github.com/mYagoSec/limusic/actions/runs/52534508993
- Windows native job completed successfully through:
  - `cargo fmt --check (native)`
  - `cargo test (native)`
  - `cargo test (karaoke)`
  - `Build limusic-login`
  - `Build limusic-native`
  - Windows import-table check
  - Packaging the Windows binary folder and uploading `limusic-native-windows`.
- The dependent `windows-setup` job downloaded that build, installed NSIS 3.13.0, then failed in version extraction before invoking makensis: `Could not read native/Cargo.toml version`.
- Cause: GitHub's Windows checkout has CRLF line endings; the PowerShell multiline regex used a strict end anchor immediately after the closing quote and did not allow the carriage return.

**Correction in this commit**
- Change the NSIS workflow's version parser to accept optional `\r` at the end of the manifest line and capture the version through the regex Match object.
- The native executable and test binaries built successfully; this correction only affects Setup packaging.

**Not done / not claimed**
- No Setup `.exe` was created in run `52534508993`; the install/uninstall smoke test was skipped.
- The corrected NSIS workflow must pass in a new PR run before the installer is considered ready.
- User-machine UI, sign-in, playback and side-by-side tests remain pending.

**Next**
- Verify the new run gets through NSIS creation and `windows-installer-smoke`.
- If all jobs pass, extract only `limusic-native-setup.exe` from the artifact and ask the owner to test it on Windows. Keep the PR in draft and do not merge.

---

### 2026-12-29 — Workflow syntax regression in CRLF-parser hotfix corrected

**New failure evidence**
- Push run `52542035644` was created as a failed workflow run with no jobs. The workflow filename, rather than its configured `name`, appeared as the run title, indicating the YAML could not be loaded.
- Inspection of the saved `native.yml` found the replacement text had been serialized incorrectly: the version parser and `$source` assignment were concatenated on one line, with the validation and version assignment missing.

**Correction**
- Rebuild the affected PowerShell block line-by-line. The parser now matches the start of the `version = "..."` line without a line-end anchor; this accepts CRLF without embedding a backslash escape in the workflow source.
- Restore the separate `$source`, `$icon`, `$output` and NSIS invocation lines.

**Not done / not claimed**
- The failed push run did not start any jobs and produced no Setup.
- The new PR run must load the YAML, complete Windows tests/build, create Setup, and pass the install/uninstall smoke test before delivery.

---

### 2026-12-29 — Removed duplicate trailing fragment that prevented the Native workflow from loading

**Evidence**
- Push run `52542035644` failed before creating any job. The run title was the workflow path rather than `Native app`, which pointed to a YAML load/parse failure.
- The saved `native.yml` contained a complete valid Windows job graph followed by an accidental duplicated fragment after the final smoke-test step, including an extra `)` and a second copy of NSIS/smoke steps.
- The CRLF version parser itself is now correctly represented as a line match without an end anchor.

**Correction**
- Truncate the workflow file at its intended final `windows-installer-smoke` command, removing the extra closing character and duplicate tail.

**Not done / not claimed**
- The malformed workflow run did not start any jobs; there is still no Setup from that run.
- The next run must demonstrate that GitHub loads the workflow and reaches all three Windows jobs: compile/test, NSIS Setup, and install/uninstall smoke.

---

### 2026-12-29 — Setup.exe gerado; smoke test encontrou apenas caminho incorreto do script

**Evidência no HEAD `df87726b319698bb3871eac890d9fc661bea8640`**
- Run `Checks` `52542550549` terminou com sucesso no Windows.
- Run `Native app` `52542550596`: job principal Windows passou em `cargo fmt`, testes nativos, testes de karaokê, build de `limusic-login` e `limusic-native`, verificação da tabela de imports e empacotamento.
- `windows-setup` também passou: NSIS 3.13.0 gerou e publicou o artifact `limusic-native-windows-setup` (75.673.513 bytes). Portanto, um Setup.exe real foi produzido pelo CI.
- Única falha restante: `windows-installer-smoke` não chegou a iniciar o teste. O workflow chamava `./scripts/test-windows-setup.ps1`, mas o arquivo está em `.github/scripts/test-windows-setup.ps1`. O PowerShell reportou que o comando não foi encontrado; não é uma falha do instalador nem do teste em si.

**Correção neste commit**
- Apontar o job para `./.github/scripts/test-windows-setup.ps1` (localização efetiva do script).
- Limpar comentário antigo do job NSIS que ainda mencionava empacotamento Linux, embora toda a operação seja Windows-only.

**Não feito / não alegar**
- O smoke test de instalação, `--self-check`, desinstalação e preservação dos canários upstream ainda não executou; permanece sem resultado.
- Não distribuir o Setup gerado antes de o smoke test passar. O artifact é válido como produto de build, mas ainda não está qualificado pela validação de instalação/desinstalação.
- O teste manual no Windows do responsável (primeiro start, login, áudio/vídeo, teclas multimídia e uso prolongado) continua pendente.

**Próximo**
- Confirmar nova execução de `Checks` e `Native app` no HEAD deste commit. Esperado: build/Setup continuam verdes e `windows-installer-smoke` executa o script em `.github/scripts/` e termina em sucesso.
- Só então extrair e entregar o executável `limusic-native-setup.exe`; manter PR #1 em draft e não mesclar sem aprovação explícita.

---
### 2026-12-29 — Windows Setup aprovado no CI; artefato extraído para teste manual

**Estado exato do código validado**
- Repositório: mYagoSec/limusic.
- Branch: work/continuity-handoff.
- Commit de software validado: 753f5056d53debf4afbe4fac07d3946508319d54 (ci: invoke the Windows installer smoke test from its actual path).
- PR #1 continua aberta em draft, com destino dev; não foi mesclada.
- Os workflows de PR executaram sobre o merge temporário 992733a09eeae2aeab2a09fb049103bf99535516 (HEAD acima + base f14ef08d73903773c24201fc33b92e74f36899e8). O código da branch não foi alterado pelo merge temporário.

**Resultados confirmados no GitHub Actions**
- Checks run 52554013160: sucesso. Job Windows concluiu cargo fmt --all --check, scripts de verificação, cargo test --all e cargo clippy.
- Native app run 52554013201: sucesso nos três jobs:
  - windows: cargo fmt --check em native/, cargo test --release em native/, cargo test --release -p karaoke, builds release de limusic-login e limusic-native, verificação de imports (46 DLLs, correspondendo exatamente à allow-list), montagem do diretório com sete arquivos e upload do artifact.
  - windows-setup: NSIS 3.13.0 instalado no runner e limusic-native-setup.exe gerado com 75.676.400 bytes; artifact limusic-native-windows-setup publicado.
  - windows-installer-smoke: executou o script ./.github/scripts/test-windows-setup.ps1 no caminho corrigido. O log mostra instalação silenciosa, limusic-native.exe --self-check com exit code zero, desinstalação silenciosa e a mensagem final PASS. Os canários de diretório/perfil/atalho/registro/protocolo/autostart upstream permaneceram intactos; os dados do perfil do fork sobreviveram à desinstalação.
- O runner usado foi Windows Server 2025. A aprovação é de CI Windows, não uma validação visual em uma instalação desktop Windows 10/11 do responsável.
- PR gate run 52554815413 terminou em startup_failure sem jobs. O próprio .github/workflows/pr-gate.yml documenta que GitHub exige habilitar pull_request_target nas políticas do repositório público para esse workflow. Isso não bloqueou nem alterou os resultados dos workflows Checks e Native app.

**Artefato obtido e conferido**
- Artifact Actions: ID 18162530182, nome limusic-native-windows-setup, expira em 2027-01-12T16:10:01Z.
- O ZIP do artifact foi baixado e seu SHA-256 local (76490818eda1c0d9cf391a2609062d8ca3db2f461631236f2924a9003351aa59) coincide com o digest SHA-256 informado pelo GitHub.
- O ZIP contém somente limusic-native-setup.exe (75.676.400 bytes). O executável extraído é um instalador NSIS PE para Windows x64; SHA-256: 697a9c63227efca37506f21695d8cfd9412eb055dd86b6fb1e53024208fefabd.
- O arquivo é um artifact de teste de CI com retenção limitada, não um release publicado. Este workflow não assina o Setup nem ativa o updater.

**Inspeção de código e decisões preservadas**
- native/packaging/windows/installer.nsi confirma instalação per-user em %LOCALAPPDATA%\Programs\Limusic mYagoSec, atalho próprio e registro de desinstalação próprio; registra somente limusic-myagosec:// e remove apenas seus próprios registros.
- native/src/main.rs mantém APP_IDENTIFIER = com.myagosec.limusic e APP_ID = limusic-myagosec; native/src/update.rs permanece fail-closed sem manifesto/chave do fork. Isso segue F11/F12 e a forma de instalação definida em D87, respeitando o isolamento do fork.
- Nenhum código do aplicativo ou dependência foi alterado neste marco de validação. O commit 753f5056... corrigiu o caminho do script no .github/workflows/native.yml; o script de smoke test existente foi executado sem edição nesta etapa. native/packaging/windows/installer.nsi, native/src/main.rs e native/src/update.rs foram inspecionados e não modificados.
- Os builds concluíram com warnings de compilador/clippy, inclusive LNK4098 e avisos de código não usado no updater mantido desativado; não houve erro de build ou teste. Não foi feita limpeza desses avisos neste marco.

**Limites e pendências — não declarar concluídos**
- O smoke test usa canários simulados para demonstrar isolamento; não instalou uma cópia real do app upstream no runner.
- O script não testa atualização sobre uma instalação anterior com /UPDATE, nem a execução da interface gráfica.
- Não foram testados manualmente no desktop do responsável: primeiro start com janela real, login Google, reprodução de áudio, vídeo musical, seek, teclas multimídia, bandeja/notificações e estabilidade prolongada.
- A validação de instalação/CI pode ser marcada como aprovada; o item amplo de paridade/validação Windows em native/PARITY.md permanece pendente até os testes adicionais acima. Não marcar reprodução, vídeo, desempenho ou release como validados.
- Não há assinatura Authenticode nem publicação em Releases. Não mesclar PR #1 sem aprovação explícita.

**Próximo ponto de retomada**
- O responsável informou em 2026-12-29 que a versão instalada está funcionando. O registro dessa validação geral está na entrada seguinte. Continuam pendentes como ensaios separados: atualização sobre instalação existente (`/UPDATE`), soak prolongado e medições de CPU/RAM/GPU.
---

### 2026-12-29 — Validação manual reportada e testes de sequência do Scrobbler

**Relato do responsável**
- O responsável informou que está tudo funcionando após testar a versão Windows entregue. Registro isso como aprovação manual geral do build instalado.
- O relato não veio acompanhado de logs por cenário nem de métricas; não equivale a um soak formal de 8 horas, medição de CPU/RAM/GPU, nem ao teste do caminho de atualização NSIS `/UPDATE`. Esses itens continuam separados e pendentes.

**Primeiro trabalho da Etapa 1**
- Arquivo alterado: `crates/core/src/lastfm.rs`.
- Corrigido o comentário do módulo que ainda dizia que o limiar de scrobble usava diretamente a posição e podia disparar em seek. O código vigente acumula deltas positivos de posição até 5 segundos e ignora recuos/saltos maiores; isso é uma aproximação de tempo ouvido, não uma medição independente de saída contínua de áudio.
- Acrescentados quatro testes assíncronos do estado interno do `Scrobbler`, sem credenciais e sem chamadas de rede:
  - uma faixa nova reseta timestamp, duração, posição anterior, tempo ouvido e latch;
  - Repeat One na mesma faixa inicia nova sequência;
  - alternar entre Song e Video mantém a mesma sequência e não libera outro scrobble;
  - completar o álbum enriquece apenas a faixa atual sem reiniciar o relógio; respostas antigas são descartadas.
- Nenhum código de player, vídeo musical, UI ou engine foi alterado. Nenhuma dependência foi adicionada.
- Limite dos testes: validam transições de estado e o latch, não a entrega real aos endpoints Last.fm/ListenBrainz nem o transporte HTTP.

**Validação automatizada dos testes do Scrobbler**
- `Checks` run `52616420896`, no commit `fa21b78b00d2bde1701898e1dece4dc2811fa30a`: sucesso completo. `cargo fmt --all --check`, scripts do repositório, `cargo test --all` (incluindo os quatro testes novos) e `cargo clippy` passaram.
- `Native app` run `52616420822`, no mesmo commit: `cargo fmt --check (native)`, `cargo test (native)`, `cargo test (karaoke)` e build de `limusic-login` passaram. A compilação de `limusic-native` ainda estava em andamento quando a etapa de renderização foi preparada; não registrar esse run como sucesso integral.

**Próxima validação técnica**
- Generalizar a origem dos quadros sem alterar o caminho dos clipes musicais; executar CI do commit que contém essa refatoração. Depois, protótipo isolado de LoopPlayer e V1/V2 no Windows. Não iniciar provedores nem UI de Animated Artwork antes desses gates.

---

### 2026-12-29 — Origem de quadros desacoplada de `Decks` (implementação em validação)

**Objetivo**
- Preparar `VideoFrames` para receber um consumidor independente do player musical, sem mudar o comportamento visível dos clipes musicais.

**Implementação neste marco**
- Arquivo: `crates/player/src/frames.rs`.
- Nova trait interna `FrameSource`: fornece MPV por slot, slot ativo, política de visibilidade e notificação quando um slot é adicionado.
- `Decks` implementa `FrameSource` como adaptador do caminho existente: slot 0/1, `active` atual, `video::set_visible` e `on_new_deck` original.
- `VideoFrames::from_source` monta o mesmo renderizador a partir de `Arc<dyn FrameSource>`. `Player::video_frames` mantém a API pública e delega ao adaptador `Decks`.
- O renderizador continua limitado a dois slots; uma fonte secundária poderá usar somente o slot 0 e manter seu MPV fora da fila/decks de áudio.
- A referência do MPV é clonada em `Arc` para a vida dos callbacks assíncronos; o acesso ao slot ativo é limitado com `get`, sem indexação que possa entrar em pânico caso uma fonte viole o contrato.
- Nenhuma dependência nova, código de UI, configuração de áudio, deck principal ou lógica de busca/download foi alterada.

**Limites**
- Esta etapa só cria a abstração. `LoopPlayer` ainda não foi implementado, nenhum MP4 local foi testado por este código e nenhuma combinação V1 foi medida.
- O commit desta refatoração ainda precisa passar `Checks` e `Native app`; até lá, não marcar a tarefa de generalização como concluída.

---

### 2026-12-29 — Protótipo `LoopPlayer` isolado e exemplo local (implementação em validação)

**Implementação preparada**
- Novo `crates/player/src/loops.rs`: `LoopPlayer` possui seu próprio `Arc<Mpv>`, não participa de `Decks` nem de áudio, usa `aid=no`, `ao=null`, mute/volume zero, `vo=libmpv`, `loop-file=inf`, `panscan=1.0` e visibilidade controlada pelo `VideoFrames`.
- `load_file` canonicaliza e aceita apenas arquivo local existente; rejeita URLs, diretórios e caminhos que não podem ser representados como texto.
- Extraído `ensure_mpv_locale()` para garantir a inicialização única do locale antes de qualquer MPV, inclusive quando o protótipo é usado sem criar primeiro `Player`.
- Novo exemplo `crates/player/examples/loop_video.rs`: recebe um caminho local e duração (padrão 3600 s), cria renderizador a 720×720, imprime quadros recebidos por segundo, esconde o vídeo e aguarda a liberação dos contextos.
- Testes de unidade verificam URL recusada, diretório recusado e canonicalização de arquivo local com espaços.
- Nova decisão `F15` registra que qualquer vídeo decorativo usa fonte silenciosa separada, nunca os decks de áudio.

**Limites**
- O MP4 é fornecido externamente na máquina de teste; nenhum vídeo protegido ou arquivo do responsável entra no repositório.
- Isso é protótipo de reprodução local, não a escolha final V1. `hwdec=auto-safe` é apenas candidato inicial; a matriz GL/software × hwdec on/off continua pendente no Windows.
- Ainda precisa de `cargo fmt`, testes, build nativo e execução real com arquivo local antes de marcar a tarefa como concluída.

---

### 2026-12-29 — Ajuste de `rustfmt` do protótipo

- `Checks` run `52624929603` parou somente em `cargo fmt --all --check`, com duas diferenças de estilo no prazo do exemplo e no `if` do slot único. Os passos de teste foram pulados; não houve falha funcional.
- `Native app` run `52624929541` passou em `cargo fmt --check (native)` e ainda estava em `cargo test (native)` quando este ajuste foi preparado.
- As duas linhas foram alinhadas à saída exata do formatador; a nova execução é a referência para validar o protótipo.

---

### 2026-12-29 — CI completa do protótipo `LoopPlayer` e teste real de inicialização

**Validação concluída no commit `f8e3a5aabb931617c4e60f353ddb57620daa005e`**
- `Checks` run `52625293955`: sucesso. Passaram `cargo fmt --all --check`, scripts, `cargo test --all` (incluindo testes do Scrobbler e validação de caminhos do LoopPlayer), `cargo check -p player --examples` e `cargo clippy`.
- `Native app` run `52625293952`: sucesso nos três jobs. `windows`: formato nativo, `cargo test (native)`, `cargo test (karaoke)`, build de `limusic-login` e `limusic-native`, import-table check, package e upload; `windows-setup`: NSIS Setup criado e enviado; `windows-installer-smoke`: instalação, self-check, desinstalação e preservação dos canários upstream passaram.
- Artefato runtime `limusic-native-windows`: ID `18191121176`, 108.415.608 bytes, expira em `2027-01-12T22:40:57Z`. Setup `limusic-native-windows-setup`: ID `18190023322`, 75.657.347 bytes, expira em `2027-01-12T22:46:10Z`. São artefatos temporários de CI, não Releases nem instaladores assinados.
- O PR #1 continua aberto em draft, sem merge. A aprovação da CI não substitui a regressão manual em Windows 10/11 do vídeo musical/crossfade/teatro nem o teste real de MP4 local.

**Teste adicional de inicialização incluído neste commit**
- `crates/player/src/loops.rs`: novo teste `initializes_as_a_muted_and_paused_instance` cria o MPV independente e lê as propriedades `pause` e `mute`, confirmando ambas ativas sem abrir mídia ou criar contexto de renderização.
- Esse teste passou em `cargo test --all` do commit `24548aa7d5ceff74c6a923c279d6119ab9c062b6` (`Checks` run `52632051065`): criação de MPV independente e leitura de `pause=true` e `mute=true`, sem abrir mídia ou criar contexto de renderização.

**Próximo ponto**
- Validar esse smoke test na CI; em seguida preparar a execução local com MP4 e a matriz V1 (GL/software × hwdec on/off). Não escolher backend com base no runner virtual do GitHub.

---

### 2026-12-29 — Smoke test MPV, Windows Setup e pipeline completa aprovados

**Resultado do commit de software `24548aa7d5ceff74c6a923c279d6119ab9c062b6`**
- `Checks` run `52632051065`: sucesso completo. `cargo fmt --all --check`, scripts, `cargo test --all` (inclui `initializes_as_a_muted_and_paused_instance`), `cargo check -p player --examples` e `cargo clippy` passaram.
- `Native app` run `52632051074`: sucesso completo nos três jobs:
  - `windows` job `162872621586`: formatação nativa, `cargo test (native)`, `cargo test (karaoke)`, build de `limusic-login`, build de `limusic-native`, import table check, package e upload passaram.
  - `windows-setup` job `162888902253`: NSIS instalou e gerou o Setup; upload do artefato passou.
  - `windows-installer-smoke` job `162889983089`: log confirmou instalação silenciosa, self-check e desinstalação. Linha final: `PASS: Windows Setup installs and self-checks; uninstall removes only fork registrations and preserves upstream canaries and user data.`
- Artefato runtime `limusic-native-windows`: ID `18193636823`, 108.415.605 bytes, SHA-256 `0fee47dab4bb8fd3b5172ac29b2b64ac46eca69279c60729a0f924d226e5ba03`, expira em `2027-01-12T23:28:10Z`.
- Artefato Setup `limusic-native-windows-setup`: ID `18192553451`, 75.661.122 bytes, SHA-256 `e3c430c4c0d1f0b2b35d0aa8244cbd14c17e0cc102fd9b393c81eeb2b917f046`, expira em `2027-01-12T23:30:28Z`.
- Os artefatos são temporários do GitHub Actions, não Releases e não assinados Authenticode.
- O PR #1 permanece aberto em draft, head `24548aa...`, sem merge.

**O que esse marco valida**
- O `LoopPlayer` cria uma instância libmpv independente e silenciosa no Windows; o teste confirma propriedades `pause` e `mute`.
- O exemplo `loop_video` compila; o binário nativo do app também compila e o Setup passa no smoke de instalação/desinstalação.

**O que permanece pendente**
- Nenhum MP4 local foi carregado neste CI; não validar V2 nem reprodução sem salto/quadro preto.
- Nenhuma matriz V1 foi medida: OpenGL/software × hwdec on/off precisa ser executada no Windows físico do responsável, com CPU, memória, GPU e FPS registrados.
- Ainda falta regressão manual de vídeo musical, crossfade e teatro após a abstração `FrameSource`; o smoke do instalador não substitui esses testes.

**Resultado da próxima unidade**
- A seleção de modos foi implementada depois, em commits posteriores: consulte o registro “modos V1 selecionáveis” abaixo. A execução em Windows e as medições V1/V2 continuam pendentes.

---
### 2026-12-29 — modos V1 selecionáveis no LoopPlayer (implementação; validação pendente)

**Estado confirmado antes do trabalho**
- Repositório: `mYagoSec/limusic`.
- Branch: `work/continuity-handoff`, que também é a head do PR #1 em draft, destino `dev`.
- HEAD anterior: `d98d52eb314e58999999beaa24609ce2768b748e`.
- Código inspecionado: `LoopPlayer::new` fixava `hwdec=auto-safe`; `loop_video` aceitava somente arquivo/duração; `Out::new` tentava OpenGL e caía silenciosamente para renderização software. O player musical usava o mesmo renderer automático.

**Commits desta unidade**
- `ae460d08fd10c948cac14fd4310bc4cfd7169420` — `feat(player): expose strict LoopPlayer V1 test modes`.
- `d731e510130cfa6b495194988339783aaff12bed` — ajuste de formatação dos novos trechos e preservação do link rustdoc de `IDLE_GRACE`.
- `53c7f20c8cb43a48da2dc9c2b11262bbb1f634d6` — `feat(player): report active loop video decoder`.
- `46e9229c93d6f75c15ae70b59839980d6903032d` — deixa `--hwdec auto-safe|off` explícito; mantém `on` como alias compatível.
- `ec7963ad2dd246e47e2eabfa0eae489ab31fbd2b` — calcula `delivered FPS` dividindo os frames entregues pelo tempo real do intervalo, em vez de assumir que cada amostra dura exatamente um segundo.
- `658997eb67bb724b6d475850c48af1920488e5db` — inicia a duração apenas após o primeiro frame entregue, com timeout de 30 s para evitar medições sem vídeo.
- Este registro é uma atualização documental posterior; a branch pode ter um HEAD posterior ao último commit de código listado.

**Arquivos modificados**
- `crates/player/src/frames.rs`: novo `FrameRenderMode::{Auto, OpenGl, Software}`; falhas de inicialização dos modos estritos são guardadas e consultáveis por `VideoFrames::renderer_error()`. O caminho público de `Player::video_frames` continua usando `Auto`.
- `crates/player/src/loops.rs`: novo `LoopHwdec::{AutoSafe, Disabled}` e `LoopPlayer::with_hwdec`; `LoopPlayer::new()` continua delegando ao padrão anterior `auto-safe`. Nova consulta `current_hwdec()` lê a propriedade MPV `hwdec-current`.
- `crates/player/examples/loop_video.rs`: opções `--renderer auto|gl|software` e `--hwdec auto-safe|off` (o alias `on` continua aceito), compatíveis com o argumento posicional anterior de duração; imprime frames entregues, taxa real por tempo decorrido, intervalo, tamanho do último quadro, modo solicitado e decoder efetivamente ativo; aguarda o primeiro frame até 30 s e mede somente após esse aquecimento. OpenGL e software são seleções estritas, sem fallback silencioso.
- `crates/player/src/lib.rs`: exporta os novos enums públicos.

**Preservação e limites**
- Nenhuma alteração no motor principal de áudio, nos decks, no GPUI, na UI, em provedores, cache, conta ou scrobbling.
- O player musical continua com renderização automática e fallback original.
- O `LoopPlayer` continua sendo uma instância libmpv independente, muda e limitada a arquivo local.
- `auto-safe` é exatamente o alias `auto` do MPV: tenta apenas decoders seguros permitidos; não garante uso de GPU. O exemplo agora reporta `hwdec-current`; `no` indica decodificação por software, e a propriedade pode ficar indisponível antes de o decoder ser carregado (manual oficial: https://mpv.io/manual/stable/#options-hwdec).
- Nenhuma dependência nova foi adicionada.

**Testes e evidências — não confundir com aprovação**
- Foram adicionados/estendidos testes em `crates/player/src/loops.rs`: o smoke de inicialização também verifica `hwdec=auto-safe`, e `can_disable_hardware_decoding_for_v1_measurements` verifica `hwdec=no`.
- **Não executei** `cargo fmt`, `cargo test`, `cargo check`, compilação nativa ou MP4 local nesta unidade. Não há resultado local que possa ser marcado como aprovado.
- A taxa impressa pelo exemplo é `delivered FPS` (quadros recebidos no callback, divididos pelo intervalo real da amostra); não é a taxa física do monitor nem prova isolada de frames efetivamente apresentados. A duração solicitada começa após a primeira entrega; se nenhum frame chegar em 30 s, o exemplo informa falha e encerra.
- Consultei os runs e os commit statuses do GitHub para os novos SHAs e não encontrei execução/status de Actions associado a eles. Os runs verdes existentes (`Checks` 52632051065 e `Native app` 52632051074) continuam associados ao SHA anterior `24548aa7d5ceff74c6a923c279d6119ab9c062b6`; eles não validam os novos arquivos.
- Imediatamente antes desta atualização documental, a conexão GitHub confirmou o PR #1 com head `05c5264c048db2939e053a55d45b46956c7b1098`; este commit atualiza o handoff em seguida. Ao retomar, consultar o HEAD do PR diretamente. A lista de Actions continua mostrando apenas os runs verdes do commit antigo `24548aa7d5ceff74c6a923c279d6119ab9c062b6`; nenhum run/status cobre os commits desta unidade. O ambiente de trabalho desta sessão não tem `cargo` instalado (`cargo: command not found`), portanto nenhum teste/compilação local foi executado.
- PR #1 foi confirmado como aberto, draft, base `dev`, head atualizada para os commits desta unidade; permanece sem merge.

**Próximo ponto obrigatório**
1. Obter validação Windows atual para o HEAD desta unidade: `cargo fmt --all --check`, `cargo test --all`, `cargo check -p player --examples` e workflows `Checks`/ `Native app`. O conector não retornou um novo run/dispatch para os SHAs desta unidade; não presumir sucesso.
2. No Windows físico, usar o mesmo MP4 local e duração para cada caso da matriz:
   - `cargo run -p player --example loop_video -- "C:\Videos\sample.mp4" 300 --renderer gl --hwdec auto-safe`
   - `cargo run -p player --example loop_video -- "C:\Videos\sample.mp4" 300 --renderer gl --hwdec off`
   - `cargo run -p player --example loop_video -- "C:\Videos\sample.mp4" 300 --renderer software --hwdec auto-safe`
   - `cargo run -p player --example loop_video -- "C:\Videos\sample.mp4" 300 --renderer software --hwdec off`
   Registrar CPU, RAM, GPU, FPS, resolução e `hwdec-current` em cada execução. Substituir o caminho de exemplo por um MP4 local real.
3. Depois, validar V2 (loop sem salto/quadro preto) e fazer regressão manual de vídeo musical, crossfade, teatro e reprodução/scrobbling de áudio. Não avançar para integrações de provedores/Animated Artwork antes desses gates.
4. Manter PR #1 em draft. Não mesclar sem aprovação explícita.

---

### 2026-12-29 — robustez do renderer, isolamento local e benchmark V1 (implementado; validação pendente)

**Estado confirmado antes desta unidade**
- Fork: `mYagoSec/limusic`.
- Branch: `work/continuity-handoff`; PR #1 para `dev`, aberta e em draft.
- Última CI completa verde consultada: SHA `24548aa7d5ceff74c6a923c279d6119ab9c062b6`. As alterações desta unidade são posteriores e não têm CI correspondente.
- Inspecionei o código real de `frames.rs`, `loops.rs`, `loop_video.rs`, `video.rs`, o caminho de criação/publicação do segundo deck em `lib.rs` e os workflows Windows.

**Correções implementadas**

1. **Falha segura do renderer**
   - `crates/player/src/frames.rs`: `renderer_failed` grava `renderer_error`, limpa `ready/running`, libera o lock e agenda `sync_visible()` fora da thread de renderização. Assim, a fonte recebe `vid=no` depois da falha, em vez de continuar decodificando sem consumidor de quadros.
   - `run()` agora resolve e valida o contexto do slot ativo antes de publicar `ready=true`; um backend/contexto ausente não chega a habilitar a decodificação.
   - `Out::active_context` concentra a resolução do contexto, tenta novamente após `ensure` e relê o slot ativo depois da segunda tentativa. Isso reduz o risco de tratar a publicação/troca normal do deck de crossfade como falha de renderer.
   - O loop de renderização agora reinicia `drawn/have` quando o slot ativo muda. O estado “já tenho um quadro” passa a pertencer ao contexto MPV correspondente, evitando reutilizar o histórico do deck anterior durante crossfade. A troca de slot também libera o throttling de glow para o novo contexto.
   - Se o contexto continuar ausente no modo Auto, o renderer retorna erro em vez de ficar aguardando indefinidamente. O áudio não é alterado por esse caminho.

2. **Tratamento explícito de falha ao criar threads auxiliares**
   - `off_thread` agora retorna `std::io::Result`, e os três chamadores tratam erros de criação de thread.
   - Falha ao agendar a atualização de visibilidade impede que o renderer continue como se tudo estivesse pronto; falha ao agendar uma consulta de dimensões é registrada.
   - A tentativa de consultar tamanho não é refeita em cada frame quando o sistema não consegue criar thread; o timestamp preserva o intervalo de atualização antes de nova tentativa.

3. **Consultas assíncronas de tamanho limitadas**
   - `Out` possui um sinalizador atômico `video_size_pending`: no máximo uma consulta de dimensões MPV fica pendente por renderer.
   - `ResetPending` usa RAII para limpar o sinalizador mesmo se a closure terminar por unwind; falha ao criar a thread também limpa o sinalizador.
   - Isso evita acumular threads MPV concorrentes e reduz respostas fora de ordem entre os dois slots durante crossfade/troca de vídeo.
   - Teste unitário garante que só uma consulta pode ser reivindicada e que o sinalizador é liberado para a próxima.

4. **Benchmark V1**
   - `crates/player/examples/loop_video.rs`: a troca do contador e a captura do instante final da amostra ocorrem antes das consultas de diagnóstico/impressão; o tempo dessas operações fica no intervalo seguinte e entra no denominador correto.
   - A espera de cada amostra é limitada ao tempo restante, sem acrescentar até um segundo à duração total.
   - Overflow de duração é validado antes da inicialização e novamente no início real da amostra. Falha em `load_file` esconde o vídeo, dá tempo para liberar contextos e tenta parar o MPV antes de sair.

5. **Isolamento do conteúdo local**
   - `crates/player/src/loops.rs`: além de rejeitar URL/diretório/caminho inexistente em `canonical_local_file`, a instância MPV define `access-references=no`.
   - Isso impede que uma playlist/referência dentro de um arquivo local abra URLs externas. Também desativa referências/recursos como ordered chapters e arquivos de referência, que o LoopPlayer decorativo não precisa.
   - O teste de inicialização verifica que a propriedade está desativada. Base técnica: manual oficial MPV, seção `--access-references`: https://mpv.io/manual/stable/#options-access-references. O manual explica que a opção desativa o seguimento de referências e cita playlists locais que contêm URLs.

**Testes adicionados/ajustados no código**
- Falha do renderer desliga visibilidade em outra thread e deixa `ready/running` falsos.
- Contexto ausente falha no modo Auto em vez de esperar indefinidamente.
- Slot ativo é reconsultado após a tentativa de recuperação de contexto.
- Trocar de slot MPV limpa o histórico de quadros do deck anterior; acordar no mesmo slot preserva o quadro já entregue.
- Apenas uma consulta de tamanho pode ficar pendente; o sinalizador pode ser liberado e reivindicado novamente.
- Smoke do LoopPlayer também confere `access-references=false`, além de mute/pause/hwdec.
- Testes escritos não equivalem a testes executados.

**Commits de código desta unidade**
- `23124967c8854e6efdc43b72b57c51ba2864e8b3` — `fix(player): require active render context before enabling video`.
- `f1f103dc2ac2fee80d33fc4755bfc8b3ce863bd0` — `test(player): cover active deck changes during context retry`.
- `31888e57424c608d3e89eea86e6bce62ecf10b63` — `fix(player): report frame worker spawn failures`.
- `d9e861a270a9873bc7bf2092bf4c9039ad137993` — `style(player): format active slot retry test`.
- `747732dbf14b8f0c13fd9edb7072cc7e8c84d5b0` — `fix(player): serialize video size queries`.
- `8b226deda8d1e7808aa8e45e90c2f29a894ea08f` — `fix(player): bound pending video size queries`.
- `1c04c6eb138069be89b37efc4f682cded8c5e636` — `test(player): prevent overlapping video size queries`.
- `e73d6f1d1d4737e9c71b65f33d4367bc9d478d2c` — `fix(test): import atomic flag in renderer tests`.
- `65a427ce3c34f1ae7501f8417426b66688c658b4` — `fix(player): back off after size query spawn failure`.
- `750c98bd5fa6191beeb51900180951acb3f11f25` — `test(player): avoid debug bound in context failure assertion`.
- `15572c8a797ce23f2bb983c0bba88c529acba003` — `fix(player): block remote references in loop media`.
- `2c5c9c6e83aa5258debd56098087970c2fb383dd` — `fix(player): reset frame history when crossfade deck changes`.

**Arquivos de código afetados**
- `crates/player/src/frames.rs`: contexto ativo, falhas, off-thread Result, consultas de tamanho limitadas e testes.
- `crates/player/src/loops.rs`: bloqueio de referências externas e teste de configuração.
- A etapa anterior também modificou `crates/player/examples/loop_video.rs` para medição/limpeza de falhas.
- Sem dependências novas, sem alterações ao motor de áudio, UI, providers, biblioteca ou scrobbling.

**Validação e evidências**
- O último commit verde conhecido (`24548...`) é ancestral da branch; a comparação atual com `dev` confirmou a branch à frente e sem commits atrás; obter a contagem exata novamente ao retomar, pois cada atualização deste handoff também gera um commit. Consultar novamente ao retomar.
- Último `Checks` histórico verde [52632051065](https://github.com/mYagoSec/limusic/actions/runs/52632051065), SHA `24548aa7d5ceff74c6a923c279d6119ab9c062b6`: passou `cargo fmt --all --check`, scripts, `cargo test --all`, `cargo check -p player --examples` e `cargo clippy`.
- Último `Native app` histórico verde [52632051074](https://github.com/mYagoSec/limusic/actions/runs/52632051074), mesmo SHA: os três jobs passaram — testes/build Windows, import table, package, NSIS Setup e smoke de instalação/self-check/desinstalação preservando canários upstream.
- Esses workflows são anteriores a todas as mudanças desta unidade.
- A sessão local não tem `cargo`, `rustc` nem `rustfmt`; verificado também que não há executáveis desses nomes em `/usr` ou `/opt`. **Não executei** formatação, testes, compilação, MP4 local ou medição de GPU. Nenhum teste novo está aprovado.
- A branch atual ainda não tem status/check/run correspondente ao último código consultado. Não atribuir os workflows verdes do SHA antigo ao HEAD atual.

**Próximo ponto exato**
1. Verificar HEAD/PR e consultar os workflows/check-runs por SHA, sem criar commits vazios ou alegar que um run antigo valida o código novo.
2. Obter CI Windows/MSVC atual. Validar `cargo fmt --all --check`, `cargo test --all`, `cargo check -p player --examples`, Clippy e os três jobs de `Native app`. Corrigir qualquer falha.
3. No Windows físico, executar a matriz V1 com o mesmo MP4/duração:
   - `cargo run -p player --example loop_video -- "C:\\Videos\\sample.mp4" 300 --renderer gl --hwdec auto-safe`
   - `cargo run -p player --example loop_video -- "C:\\Videos\\sample.mp4" 300 --renderer gl --hwdec off`
   - `cargo run -p player --example loop_video -- "C:\\Videos\\sample.mp4" 300 --renderer software --hwdec auto-safe`
   - `cargo run -p player --example loop_video -- "C:\\Videos\\sample.mp4" 300 --renderer software --hwdec off`
   Registrar CPU, RAM, GPU, resolução, delivered FPS e `hwdec-current`.
4. Depois da matriz: V2 (loop sem salto/quadro preto) e regressão manual de vídeo musical, crossfade, modo teatro, áudio e scrobbling. Não iniciar providers/Animated Artwork antes desses gates.
5. PR #1 permanece Draft, sem merge. Não mesclar sem autorização explícita.


---

## 10. Prompt global de continuidade (copiar em qualquer conversa)

O prompt abaixo é intencionalmente independente de etapa. Pode ser usado agora, no meio do desenvolvimento ou perto da conclusão.

```text
Estamos continuando o projeto do fork LiMusic no GitHub:
https://github.com/mYagoSec/limusic

Sua tarefa não é começar uma etapa fixa. Sua tarefa é reconstruir o estado real do projeto e continuar de onde o trabalho efetivamente parou.

PROTOCOLO OBRIGATÓRIO DE RETOMADA

1. Leia integralmente o PROJECT_HANDOFF.md na branch de trabalho atual.
2. Leia integralmente docs/cloud-analysis/PROJECT_DIRECTION_1.md.
3. Leia o PDF docs/cloud-analysis/LIMUSIC_ANALISE_TECNICA_1.pdf (33 páginas). Se o PDF estiver anexado à conversa, inspecione esse arquivo; caso contrário, abra a cópia do GitHub. Não use apenas resumos, snippets ou o log como substitutos do PDF.
4. Leia as regras aplicáveis do repositório: native/AGENTS.md, native/README.md, native/PARITY.md e native/SCREENS.md. Consulte native/DECISIONS.md quando necessário.
5. Verifique o GitHub antes de editar: branches, HEAD, commits recentes, árvore e arquivos reais. Confirme qual branch contém as mudanças, compare com dev e upstream, examine o histórico e os testes. Não confie cegamente em nomes ou status escritos no handoff.
6. O código atual, os testes e o comportamento reproduzido prevalecem sobre o handoff e os documentos. Se houver divergência, registre-a e resolva-a antes de avançar.
7. Identifique tarefas já concluídas, parcialmente concluídas, revertidas, quebradas ou ainda não iniciadas inspecionando código e testes. Não repita trabalho concluído e não marque algo como concluído apenas porque o Markdown diz isso.
8. Encontre a próxima menor tarefa realmente pendente, respeitando dependências, critérios de aceitação e decisões do responsável. Não escolha uma etapa fixa com base neste prompt.
9. Trabalhe no fork, em branch de trabalho própria. Nunca faça commit no repositório original. Siga as regras locais de PR para dev; não faça merge sem aprovação explícita. Não force push nem sobrescreva trabalho existente.
10. Antes de editar, explique para si mesmo o escopo e os arquivos necessários. Faça mudanças pequenas, coesas, reversíveis e sem reescrever partes não relacionadas. Engine/rede/regras ficam em crates/core; UI apenas pede e desenha. Não invente API GPUI nem adicione dependência sem justificativa e aprovação quando necessária.
11. Proteja reprodução e dados: não misture o perfil do fork com o original; o updater não pode apontar para releases/chaves do upstream; não exponha tokens/cookies/segredos; não altere ou migre perfis reais sem plano seguro. Preserve todas as funcionalidades listadas no handoff.
12. Teste a mudança no nível adequado: testes unitários, integração, compilação, formatação, CI e execução visual quando aplicável. Mudanças em player/core exigem regressões de áudio e scrobbling. Diferencie claramente o que foi testado do que apenas foi inspecionado. Não alegue sucesso sem resultado.
13. Atualize PROJECT_HANDOFF.md no mesmo branch após cada marco relevante. Registre data, branch, HEAD/commit, arquivos alterados, o que ficou realmente pronto, testes e resultados, limitações, decisões, riscos e próximo ponto de retomada. Mantenha o contexto do produto e os links das fontes. Não transforme o log em uma lista de intenções: registre evidências concretas.
14. Atualize o log com frequência suficiente para outra sessão retomar sem depender desta conversa, mas não faça commits separados para cada detalhe trivial. Não apague histórico relevante; mantenha o estado atual e um histórico conciso dos marcos.
15. Ao terminar a sessão, deixe o handoff coerente com o código e informe o commit/branch exatos, testes realmente executados e qualquer bloqueio que exija decisão do responsável.

REGRAS DE PRODUTO INEGOCIÁVEIS
- Áudio correto e estável > conteúdo correto > desempenho > aparência.
- Não reescrever LiMusic, nem trocar Rust/GPUI/libmpv.
- YouTube Music continua sendo a única fonte de busca, metadados e reprodução.
- Preservar Last.fm, ListenBrainz, importação Spotify existente e todas as funcionalidades atuais.
- Spotify novo: somente Canvas, opcional e desligado por padrão.
- Tidal: somente provedor de capa animada; sem cliente/login/biblioteca/playlists.
- Não criar tela Now Playing do BitChord; arte animada ocupa o espaço de capa existente.
- Artist Hero Video, Animated Artwork, foto promocional, avatar, logo, wordmark e assinatura são conceitos distintos.
- Um LoopPlayer mudo e separado do áudio; no máximo um vídeo decorativo ativo; arquivo local; nunca bloquear thread de UI/áudio.
- Fallback estático sempre disponível.
- Erro de rede nunca vira ausência persistida. “Erro” e “miss” são estados diferentes.
- Correspondência de faixa/artista/álbum deve ser estrita; na dúvida, não mostrar mídia.
- Não copiar bugs conhecidos de BitChord/LastWave.
- Testar progressivamente, uma unidade coerente por vez, sem acumular regressões.

O produto é exclusivo para Windows 10/11 x64. O único artefato entregável é o Setup NSIS `.exe`: não executar nem solicitar workflows de macOS/Linux e não criar ZIP portátil, AppImage, `.deb` ou `.rpm`. Se o GitHub Actions armazenar o Setup dentro de um contêiner ZIP, extraia-o e apresente apenas o executável Setup ao responsável. O assistente deve iniciar workflows por commits de trabalho significativos na branch da PR quando não houver uma ação de dispatch disponível; nunca criar commits vazios ou artificiais.

Os identificadores técnicos atuais do fork são `com.myagosec.limusic` (perfil/config/instância/notificações) e `limusic-myagosec` (desktop ID e scheme). Preserve-os para manter isolamento, salvo decisão explícita em contrário. Eles não são o nome comercial final: enquanto o responsável não decidir a marca visível, mantenha o rótulo provisório `Limusic` e não invente uma reidentidade.

Comece pela verificação do estado atual do repositório e do código. Só depois decida o que fazer. Não pergunte novamente algo que já esteja respondido no histórico ou no handoff. Seja honesto sobre limitações e não prometa trabalho em segundo plano.
```

---

### 2026-12-29 — validação manual Windows consolidada no workflow Native app

**Mudança**
- `.github/workflows/native.yml` agora inclui, antes de compilar/empacotar o app, a validação do workspace raiz no mesmo runner Windows/MSVC: `cargo fmt --all --check`, scripts Node, `cargo test --all`, `cargo check -p player --examples` e `cargo clippy --all-targets` (este último continua informativo, conforme a política existente de warnings).
- O teste de engine injeta o diretório `.libmpv` no `PATH`, pois seus binários de teste carregam `libmpv-2.dll`.
- A execução manual de `Native app` passa a ser a única entrada manual necessária para testar engine + build nativo + Setup + smoke de instalação. O workflow `Checks` continua como verificação automática em atualizações de PR.

**Validação**
- Alteração de workflow e documentação revisada estaticamente.
- Ainda não foi executada em Actions. Não atribuir resultado ao HEAD até o run manual no branch `work/continuity-handoff`.
- O workflow continua exclusivamente Windows 10/11 x64 e o único artefato de produto segue sendo o Setup NSIS. Nenhum build ou pacote Linux/macOS/ZIP foi adicionado.
- Não há alteração no código de reprodução, em provedores, UI, cache ou scrobbling.

**Próximo passo**
- Executar manualmente **Actions → Native app**, selecionando o branch `work/continuity-handoff`. O run deve incluir as verificações de engine, construir o app, gerar `limusic-native-setup.exe` e executar o smoke de instalação/desinstalação. Depois do run, verificar todos os jobs e baixar somente o artefato `limusic-native-windows-setup`.
- Se o run passar, entregar o Setup para teste real no Windows e continuar com a matriz física V1. Se falhar, corrigir o primeiro erro real e repetir.
---

### 2026-12-29 — descarte de quadros atrasados entre faixas/decks

**Problema identificado por inspeção**
- `native/src/ui/video.rs` recebe quadros do renderer numa thread e os aplica à entidade `Picture` por uma tarefa assíncrona. A troca de faixa chama `Picture::leave()`, mas o quadro não carregava identidade da origem. Um callback já enfileirado do arquivo/deck anterior podia, portanto, chegar depois da troca e substituir a imagem nova por um quadro antigo.
- O renderer também mantinha o estado de “já tenho um primeiro quadro” por slot, não por arquivo. Um novo arquivo carregado no mesmo deck podia herdar esse histórico.

**Correção implementada**
- `crates/player/src/lib.rs`: contador atômico de geração por deck, incrementado em cada `Event::FileLoaded`.
- `crates/player/src/frames.rs`: cada quadro entregue ao consumidor recebe um token privado (slot + geração); a história do primeiro quadro e a consulta assíncrona do tamanho da fonte passam a ser vinculadas ao arquivo exato. O renderer descarta o resultado se o slot ou a geração mudar enquanto o MPV o desenha; a UI volta a validar o token antes de aplicar o quadro.
- `crates/player/src/loops.rs`: o player decorativo local também avança sua geração ao abrir ou parar um arquivo.
- `native/src/ui/video.rs`: antes de aplicar um callback que estava aguardando na fila assíncrona, a UI verifica se o token ainda corresponde ao deck/arquivo ativo; quadros atrasados são descartados.

**Escopo preservado**
- Nenhuma alteração ao motor de áudio, volume, fila, seek, scrobbling, busca, provedores, arte animada ou layout.
- Nenhuma dependência foi adicionada.
- A filtragem só afeta o callback principal da imagem; os callbacks de glow permanecem com a política anterior.

**Validação**
- Revisão estática do fluxo `Event::FileLoaded` → geração por deck → renderer → fila da UI.
- Testes unitários adicionados para mudança de slot/arquivo e rejeição de quadros enfileirados após `FileLoaded`/troca de deck.
- **Não executados:** `cargo fmt`, `cargo test`, `cargo check`, Clippy, build Windows, Setup NSIS ou teste manual de vídeo. O ambiente desta sessão não possui toolchain Rust instalada; Actions ainda não iniciou uma execução para o HEAD. Não marcar a correção como aprovada até CI Windows/MSVC.
- V1/V2 e a regressão manual do vídeo musical/crossfade/teatro continuam pendentes.

**Próximo ponto**
1. Validar formatação, testes da engine/player e compilação/Setup no runner Windows.
2. Confirmar que um quadro atrasado após skip/crossfade é descartado e que o novo vídeo começa com seu primeiro quadro, sem mostrar um quadro preto persistente.
3. Depois, executar a matriz V1/V2 em Windows físico. Não iniciar providers/Animated Artwork até esses gates.

---

### 2026-12-29 — geração invalidada antes das transições de MPV

**Ajuste de robustez após revisão do primeiro patch**
- A primeira implementação incrementava a geração em `FileLoaded`, o que ainda deixava uma janela entre o pedido de troca e a chegada desse evento. Um callback antigo podia ser consumido nesse intervalo.
- Adicionado `bump_frame_generation` e chamada antes dos comandos que substituem/carregam arquivos no deck ativo, no deck de troca manual e no deck de pré-carga.
- No caminho de playlist gapless (MPV `loadfile append`), a geração agora é invalidada no `EndFile(EOF)` antes de enviar `TrackEnded` e permitir que a fila da UI avance. `FileLoaded` continua incrementando também, cobrindo cargas internas do MPV.
- A geração é incrementada apenas para o deck correspondente; a troca de crossfade e o deck ativo continuam independentes.

**Validação**
- Revisão estática dos pontos `load_with`, `load_overlapping`, `preload`, `Event::FileLoaded` e `EndFile(EOF)`.
- `cargo fmt`, testes, build Windows e teste manual continuam não executados; aguardar CI e validação física.

---

### 2026-12-29 — invalidação também no início de crossfade manual e falha fatal

- Na troca manual com crossfade, o deck de saída continua tocando até o novo arquivo abrir. A UI, porém, já pode ter mudado para a faixa escolhida; agora o token do deck de saída também é invalidado antes do `loadfile` no deck de entrada, impedindo que um quadro antigo seja drenado depois de `Picture::leave()`.
- No caminho de erro fatal do deck ativo (`wait_event` retorna erro para `TrackFailed`/`AudioDeviceLost`), a geração também é invalidada antes de enviar o evento à camada superior.
- O pré-carregamento automático continua sem invalidar o deck ativo; o quadro da faixa atual permanece enquanto o lookahead abre. Apenas a troca manual invalida o deck de saída antecipadamente.
- Validação ainda estática; CI, compilação, testes e regressões de vídeo permanecem pendentes.
---

### 2026-12-30 — alinhamento exigido por rustfmt no Windows

- A execução real de `cargo fmt --all --check` encontrou apenas diferenças de formatação em `loop_video.rs`, `frames.rs` e `lib.rs`; não foi uma falha de compilação nem um erro de teste.
- Ajustei os trechos listados pelo log do rustfmt 1.101.0/MSVC. Nenhuma lógica adicional foi alterada neste commit.
- A próxima execução de CI precisa confirmar `cargo fmt --all --check` e avançar para testes/compilação.
---

### 2026-12-30 — não aceitar quadros enquanto o novo arquivo ainda carrega

**Brecha adicional fechada após revisão do fluxo de corrida**
- A invalidação antecipada da geração, sozinha, ainda permitia que o renderer observasse a nova geração enquanto o MPV continuava apresentando o último quadro do arquivo anterior, antes do evento `FileLoaded`.
- `Decks` agora mantém `frame_ready` por slot. Toda substituição, pré-carga, transição manual, EOF gapless ou falha invalida a prontidão e a geração antes de avançar a interface ou enviar `loadfile`.
- Apenas `Event::FileLoaded` marca novamente o deck como pronto. O renderer não gera tokens nem entrega quadros durante esse intervalo; a UI também revalida a prontidão ao consumir callbacks que já estavam na fila.
- `FrameSource` oferece uma prontidão padrão para fontes independentes, preservando o comportamento do LoopPlayer; os dois decks principais usam a prontidão explícita do MPV.
- Teste unitário ampliado para demonstrar que uma geração ainda igual não autoriza quadros enquanto a fonte está marcada como não pronta.

**Validação**
- Revisão estática dos caminhos de carga, EOF gapless, crossfade e fila de callbacks.
- Não declarar o patch aprovado até o próximo workflow Windows/MSVC executar os testes, a compilação e o smoke test do Setup.
---

### 2026-12-30 — fotografia atômica da geração e prontidão do deck

- A primeira versão do estado de prontidão usava dois átomos (`frame_generation` e `frame_ready`). A ordem de leitura entre eles deixava uma janela teórica em que o consumidor poderia observar valores de instantes diferentes.
- Agora cada `frame_generation` codifica ambos: bit menos significativo `1` = fonte pronta; bits restantes = geração. A invalidação limpa o bit e avança a geração por `fetch_update` atômico; `FileLoaded` marca o bit pronto com `fetch_or`.
- `FrameSource::source_epoch` devolve um único snapshot opcional. Renderer e UI comparam esse mesmo epoch antes e depois da renderização/entrega, evitando combinar leituras de geração e prontidão de momentos distintos.
- O `LoopPlayer` independente expõe seu próprio epoch a partir do contador local; segue separado dos decks de áudio.

**Validação**
- Ainda pendente: workflow Windows/MSVC para format, testes, build e Setup. Nenhum resultado do CI anterior no SHA `558e1cb` ou no SHA `20b669c` valida este commit novo.
---

### 2026-12-30 — validação Windows completa do epoch de frames

**Commit de código validado:** `0cabbd2345f0b1aec336b51046c0e33dd9a8819b`.

**GitHub Actions**
- `Checks` — run `52664619896`: concluído com sucesso.
- `Native app` — run `52664619840`: concluído com sucesso, incluindo os três jobs `windows`, `windows-setup` e `windows-installer-smoke`.
- Engine: `cargo fmt --all --check`, scripts Node, `cargo test --all`, `cargo check -p player --examples` e Clippy concluíram com sucesso. O Clippy ainda emite avisos do backlog existente; a etapa é informativa (`continue-on-error`).
- Nativo: `cargo fmt --check` passou; `cargo test --release` passou com **364 testes**; `cargo test --release -p karaoke` passou com **86 testes**.
- Builds `cargo build --release -p limusic-login` e `cargo build --release` (limusic-native) passaram. `Import table check` passou.
- NSIS `Install NSIS and build Setup.exe` passou e publicou o artifact. O smoke test executou instalação silenciosa, self-check e desinstalação silenciosa; resultado: `PASS`, preservando as upstream canaries e os dados do usuário.

**Instalador produzido**
- Artifact GitHub Actions: `limusic-native-windows-setup`, ID `18207636593`, associado ao run `52664619840`, SHA de código `0cabbd2345f0b1aec336b51046c0e33dd9a8819b`.
- O ZIP do artifact (75.689.773 bytes) contém somente `limusic-native-setup.exe`; não é uma distribuição portátil. Expira em `2027-01-13T03:23:26Z`.
- Installer extraído: `limusic-native-setup.exe`, tamanho **75.681.377 bytes**, SHA-256 `451d7084231a87882bf85f3b977761ba749da5fb5bd83aecac00b2c384b589d0`.
- Comandos executados no container para inspecionar/obter o `.exe` do artifact: `unzip -oq /mnt/data/limusic-native-windows-setup.zip -d /mnt/data/limusic-setup-extract`; `install -m 0644 /mnt/data/limusic-setup-extract/limusic-native-setup.exe /mnt/data/limusic-native-setup.exe`; `file /mnt/data/limusic-native-setup.exe`; `sha256sum /mnt/data/limusic-native-setup.exe`.
- O arquivo `.exe` foi extraído apenas para entrega; nenhum ZIP portátil foi criado como produto.

**Limites que continuam abertos**
- CI confirma build, testes automatizados e smoke de instalação/desinstalação; não comprova reprodução de vídeo num PC físico.
- Ainda pendentes: matriz LoopPlayer V1/V2 em Windows físico, reprodução prolongada, mudança de faixa/seek, crossfade e modo teatro usando vídeos de teste reais. Não há MP4 de teste no repositório/sessão.
- Não iniciar providers/Animated Artwork até esses gates passarem.

**Estado do PR**
- PR #1 continua `open`, `draft=true`, `merged=false`, base `dev`. Não mesclar sem aprovação explícita.
- Esta atualização do handoff é documental e registra a validação já concluída no commit de código acima; o resultado do CI não deve ser atribuído a um commit de código posterior diferente.
---

### 2026-12-30 — LoopPlayer por ID de playlist e métricas V1

**Correlação correta do carregamento**
- `crates/player/src/loops.rs`: o `LoopPlayer` deixou de confiar apenas no caminho do arquivo. Cada `load_file` captura o ID exclusivo da entrada de playlist do MPV; o epoch só fica pronto quando `FILE_LOADED` corresponde a esse mesmo ID.
- Uma thread dedicada recebe `START_FILE`, `FILE_LOADED`, `QUEUE_OVERFLOW` e `SHUTDOWN`. Um evento atrasado de uma entrada anterior — inclusive quando o mesmo caminho é carregado novamente — não pode liberar quadros para o arquivo novo. `stop` e overflow invalidam o epoch; a destruição do player encerra e aguarda a thread.
- O teste `loop_frames_wait_for_the_matching_file_loaded_event` cobre a troca de IDs, o evento atrasado e a invalidação após stop.

**Medição V1**
- `crates/player/examples/loop_video.rs` reporta quadros/FPS e, no Windows, CPU do processo por núcleo, working set e pico de memória antes, durante e depois da liberação do renderer.
- O exemplo continua aceitando duração configurável (padrão de uma hora), `--renderer auto|gl|software` e `--hwdec auto-safe|off`. Isso prepara as quatro combinações GL/software × decoder automático/desligado, mas não substitui a medição física.

**Validação até este marco**
- `Checks` run `52717894297` no commit `b7c4a34bbafc53bb56d457703b223acdc0c249e7`: sucesso.
- `Native app` run `52717894304`: a primeira tentativa encontrou a falha intermitente preexistente `eq::tests::no_change_clicks`; a segunda tentativa passou `cargo test --all (engine)`, `cargo check -p player --examples`, Clippy e `cargo fmt --check (native)`. O teste/build release nativo ainda estava em execução quando este handoff foi preparado; não atribuir resultado verde completo a esse run.

### 2026-12-30 — smoke real do LoopPlayer no CI Windows

- Adicionado `crates/player/tests/fixtures/loop-smoke.mp4`, um MP4 sintético H.264 (64×36, 4 FPS, 2 s, 8 quadros; 4.281 bytes; SHA-256 `e8f80384a7025b4a5fd0ebbabf12745cf4200a0a898c16d4cc74e0ebd9040f7d`). Não contém material de terceiros.
- O workflow `Native app` executa o exemplo durante 5 s com `--renderer software --hwdec off`. O próprio exemplo falha quando menos de dois quadros são entregues, portanto essa etapa testa MPV, o evento de carregamento/ID da playlist e a entrega real de quadros — não apenas compilação.
- A validação desse novo smoke e a reinstalação NSIS no HEAD deste marco ainda estão pendentes do workflow acionado pelo commit correspondente.
- V1/V2 em hardware físico, execução contínua de 60 minutos, 100 trocas e regressões do clipe musical/crossfade/teatro continuam pendentes. Não iniciar Providers/Animated Artwork antes desses gates.

---

### 2026-12-30 — validação completa do LoopPlayer e do instalador Windows

**Commit de código validado:** `6d2a4feaaaeebd43e2f9587be48faa441c1d39f1`.

**GitHub Actions**
- `Checks` — run `52742978488`: sucesso.
- `Native app` — run `52742978463`: sucesso nos três jobs `windows`, `windows-setup` e `windows-installer-smoke`.
- Engine: formatação e scripts passaram; `cargo test --all` passou (259 testes no primeiro grupo e 523 em outro, 13 ignorados pela configuração existente), `cargo check -p player --examples` passou e Clippy concluiu com sucesso. Clippy reporta avisos preexistentes no backlog e continua configurado como informativo (`continue-on-error`).
- Native: `cargo test --release` passou com **364 testes**; `cargo test --release -p karaoke` passou com **86 testes**; `cargo fmt --check (native)` passou.
- O smoke `LoopPlayer local MP4 smoke (software renderer)` executou o exemplo com o MP4 sintético, `--renderer software --hwdec off`, e entregou **23 quadros em 5 segundos**. O processo terminou normalmente e liberou o renderer.
- `cargo build --release -p limusic-login`, `cargo build --release` de `limusic-native`, `Import table check` e `Package` passaram.
- NSIS gerou o Setup. O teste instalado em runner Windows fez instalação silenciosa, self-check e desinstalação silenciosa. Resultado literal: `PASS`; as upstream canaries e os dados do usuário foram preservados.

**Instalador Windows x64 produzido**
- Artifact GitHub Actions: `limusic-native-windows-setup`, ID `18241040070`, run `52742978463`, commit de código `6d2a4fe...`. Expira em `2027-01-13T12:26:16Z`.
- O ZIP do artifact (75.664.573 bytes) contém exclusivamente `limusic-native-setup.exe`; não constitui versão portátil.
- Executável extraído: `limusic-native-setup.exe`, **75.656.187 bytes**, SHA-256 `430ee4600f64c653838e96dee1b6bc823fd322999a224bfa5a14685a217eda66`. Identificado localmente como instalador NSIS PE para Windows.
- Inspeção/extração: `unzip -l /mnt/data/limusic-native-windows-setup-6d2a4fe.zip`; `unzip -oq /mnt/data/limusic-native-windows-setup-6d2a4fe.zip -d /mnt/data/limusic-setup-6d2a4fe-extract`; `install -m 0644 /mnt/data/limusic-setup-6d2a4fe-extract/limusic-native-setup.exe /mnt/data/limusic-native-setup-6d2a4fe.exe`; `file /mnt/data/limusic-native-setup-6d2a4fe.exe`; `sha256sum /mnt/data/limusic-native-setup-6d2a4fe.exe`.

**Ainda pendente — não declarar concluído**
- A etapa automatizada agora confirma a abertura de um MP4 local e a entrega de quadros pelo renderer por software; ela não substitui V1/V2 em hardware físico.
- Pendentes no Windows físico: quatro combinações GL/software × hwdec auto-safe/off; sessão longa de 60 min e orçamento de memória; 100 trocas e liberação de threads/texturas/contextos; regressão de clipe musical, seek, troca de faixa, crossfade e teatro.
- Não iniciar Providers/Animated Artwork antes desses gates.

**PR**
- PR #1 permanece `open`, `draft=true`, `merged=false`, base `dev`. Não mesclar sem aprovação explícita.
- Esta entrada valida o código no commit `6d2a4fe...`. A atualização deste handoff é documental e não altera o código testado.

---

### 2026-12-30 — confirmação do Setup mais recente e plano de validação manual

**Estado do repositório**
- Branch: `work/continuity-handoff`.
- HEAD antes desta atualização documental: `115e0939fd9beee1f97d1a2b2a7811f153451a48`.
- O commit `115e0939` contém somente alterações em `PROJECT_HANDOFF.md`; o código do aplicativo continua exatamente no commit pai `6d2a4feaaaeebd43e2f9587be48faa441c1d39f1`.
- Versão declarada em `native/Cargo.toml`: `2.1.0-beta.1`.
- PR #1 permanece aberto, Draft e não mesclado. Não mesclar sem aprovação explícita.

**Validação mais recente do CI**
- `Checks` — run `52750066899`: sucesso.
- `Native app` — run `52750067028`: sucesso nos três jobs `windows`, `windows-setup` e `windows-installer-smoke`.
- O engine passou formatação, scripts, `cargo test --all` e verificação dos exemplos do player. Clippy continua informativo (`continue-on-error`) por avisos preexistentes.
- Native: `cargo fmt --check` passou; 364 testes nativos passaram; 86 testes de karaoke passaram; builds release de `limusic-login` e `limusic-native`, verificação da tabela de imports e empacotamento passaram.
- O smoke do LoopPlayer usou somente o fixture MP4 sintético local, renderizador por software e hwdec desligado, durante 5 s; entregou 23 quadros e encerrou liberando o renderer.
- O smoke do Setup instalou silenciosamente, executou `--self-check`, desinstalou e preservou as canaries do app original e os dados do usuário. Isso valida o instalador no runner limpo, não substitui validação interativa no PC do usuário.

**Artefato exato**
- Artifact: `limusic-native-windows-setup`, ID `18242199577`.
- Run: `52750067028`; HEAD de build: `115e0939fd9beee1f97d1a2b2a7811f153451a48` (código idêntico a `6d2a4fe`).
- Tamanho do ZIP de transporte do artifact: 75.661.175 bytes; digest informado pelo GitHub para o artifact: `sha256:b88ceb081eea91205fe91108f8d8749590a695b34e0ece5872c6513ba87ca0d6`.
- O ZIP do GitHub contém somente `limusic-native-setup.exe`; não é uma versão portátil. Expiração indicada: `2027-01-13T13:09:43Z`.
- Workflow: https://github.com/mYagoSec/limusic/actions/runs/52750067028

**O que o Setup atual permite validar manualmente**
- Inicialização e primeira janela; autenticação Google pelo menu da conta, quando aplicável.
- Reprodução normal a partir de Home e Search: play/pause, próximo/anterior, volume e seek.
- Regressão do clipe musical já existente: alternância Song/Video, seek, troca de faixa e modo teatro; observar sincronização, congelamento ou quadro preto.
- Teclas multimídia e controles de reprodução do Windows; mover, redimensionar, maximizar, minimizar e fechar a janela.
- O perfil do fork permanece separado do perfil upstream. A instalação normal não importa contas nem credenciais do aplicativo original; usos anteriores do próprio fork continuam no perfil do fork.

**Limite importante do artefato**
- O Setup contém o app e seus arquivos de runtime; não inclui `loop_video.exe` nem oferece controle de LoopPlayer na interface.
- O exemplo `crates/player/examples/loop_video.rs` é uma ferramenta de desenvolvimento usada no CI. Portanto, não pedir ao usuário para procurar uma opção de capa animada, Artist Hero ou benchmark LoopPlayer nesta build.
- Apple Motion Artwork, Tidal Video Cover, Spotify Canvas, Artist Hero Video, Best Part e o novo vidro ainda não estão integrados como funcionalidades de interface nesta etapa. Last.fm/ListenBrainz e demais recursos herdados devem ser preservados; não foram objeto desse smoke específico.

**Próximos gates — continuam pendentes**
- V1 físico no Windows: medir CPU/RAM/GPU nas quatro combinações GL/software × hwdec auto-safe/off.
- V2 físico: confirmar loop contínuo sem salto nem quadro preto.
- Sessão de 60 min, orçamento de memória após liberar o renderer e 100 trocas de clipe com liberação de threads/texturas/contextos.
- Regressão do clipe musical existente, seek, troca de faixa, crossfade e modo teatro em vídeos reais.
- O smoke automatizado de 5 s não aprova nenhum desses gates físicos. Não iniciar Providers/Animated Artwork antes deles.

---

### 2026-12-30 — LoopPlayer diagnostic included in Windows Setup (V1 testability)

**Implementação**
- O exemplo crates/player/examples/loop_video.rs agora mede também o maior intervalo observado entre quadros e aceita --min-frames, permitindo que o smoke do fixture de 2 s exija mais de uma passagem do loop.
- O CI exige pelo menos 12 quadros em 5 s para o fixture conhecido (8 quadros/2 s). Isso evita que um MPV que apenas abre o arquivo, mas não repete o loop, seja considerado aprovado.
- O workflow compila o exemplo em Release e o empacota no mesmo diretório de instalação como limusic-loop-test.exe. O NSIS também instala Test-LoopPlayer.ps1; a desinstalação remove ambos sem tocar no perfil do usuário.
- O script abre um seletor de arquivo local e executa as quatro combinações GL/software × hwdec auto-safe/off, por 60 s cada. Produz relatório no Desktop com FPS entregue, maior intervalo entre quadros, CPU, working set/pico de RAM e resultado individual. Não abre janela de vídeo, não altera o player de música, biblioteca ou configurações.
- A validação de GPU dedicada/utilização continua sendo observada pelo usuário em Gerenciador de Tarefas > Desempenho > GPU; não é medida pelo processo. O teste é um processo diagnóstico separado e não comprova integração no mesmo processo com os decks de áudio.

**Uso pelo testador Windows**
- Após instalar o Setup que contém esta ferramenta, executar:
  Set-ExecutionPolicy -Scope Process Bypass -Force
  & "$env:LOCALAPPDATA\Programs\Limusic mYagoSec\Test-LoopPlayer.ps1"
- Escolher um vídeo local. Não executar a sessão de uma hora ainda; o gate inicial é a matriz de quatro modos com 60 s cada.
- A ferramenta existe para testar o novo LoopPlayer; não adiciona botão ou mudança à interface do produto.

**Validação**
- O workflow Windows/MSVC deve compilar e executar o diagnostic Release, repetir o MP4 sintético, validar o parser do script instalado e concluir o smoke de instalação/desinstalação do Setup.
- Não declarar V1 aprovado com base no CI; a matriz física depende do Windows/GPU do usuário.
- V2 tem agora um smoke automatizado mais forte sobre o fixture conhecido; ainda falta inspeção física e sessão prolongada.
- Não iniciar provedores/Animated Artwork antes de V1/V2 e regressões exigidas pelo handoff.


**Ajustes de segurança do utilitário**
- O relatório agora remove o caminho absoluto do vídeo (comparação sem distinção entre maiúsculas/minúsculas e com separadores Windows/MPV), o caminho do próprio relatório e o prefixo do perfil Windows; permanece apenas o nome do arquivo de vídeo e o nome do relatório. O console e a notificação local continuam mostrando a localização do arquivo para o testador.
- Cada combinação tem timeout próprio (duração solicitada + 90 s). Se o processo travar, o script tenta encerrá-lo e aguarda a saída antes de seguir para a próxima combinação.
- O smoke do instalador analisa o script instalado com o parser do PowerShell, inicia o executável diagnóstico com `--help` e executa dois processos de teste com o mesmo nome para provar que o comando Kill encerra apenas o processo no caminho do fork.
- No Setup interativo, uma página condicional detecta o processo principal ainda em execução e apresenta o botão explícito **Kill Limusic and continue**. O clique identifica o executável pelo caminho completo via WMI/CIM e encerra somente seu PID e árvore com TaskKill, preservando qualquer aplicação upstream com o mesmo nome de arquivo; a página só permite avançar quando o executável deixa de estar bloqueado. No modo silencioso, o instalador não mata o processo automaticamente: mantém a espera limitada existente.
- Essas verificações automatizadas não substituem a execução no Windows físico. V1/V2, a sessão de 60 minutos, as 100 trocas e as regressões do vídeo musical permanecem pendentes.


## Best Part — estado atual da implementação
- Consulta direta ao endpoint público `https://www.youtube.com/youtubei/v1/next?prettyPrint=false`, usando o cliente WEB já configurado no app. A chamada é independente da sessão: não lê cookies, Visitor ID, SAPISIDHASH, dados de conta/canal ou credenciais do webview.
- Não faz uma requisição extra à página `/watch`, nem extrai API key ou token de visitante. O transporte continua respeitando o proxy configurado no app.
- O parser lê `frameworkUpdates.entityBatchUpdate.mutations[].payload.macroMarkersListEntity.markersList`. Valida marcadores, duração e intensidade, suaviza a curva, ajusta a linha de base não crescente e procura o maior residual fora dos quatro últimos segmentos.
- A busca começa após cinco segundos efetivamente reproduzidos. Só roda uma vez por faixa/geração e é ignorada em sessão privada, arquivos locais, episódios, lives, convidados Listen Together e reprodução remota.
- O cache SQLite é limitado a 5.000 faixas, com acertos por 30 dias e ausências de pico por 7 dias. A duração do corte integra a chave efetiva; cache antigo sem duração é descartado na migração.
- A ação fica junto ao Play/Pause na barra principal e no Theater, não desloca os controles, some após uso ou ao chegar perto do alvo e fica oculta durante a barra de seleção múltipla.
- A preferência pode ser desativada, entra no backup e tem rótulos em inglês e PT-BR.
- **Ainda não declarar a Etapa 6 concluída:** faltam CI verde no HEAD atual, validação de resposta real do YouTube e regressões de interface/seek no Windows. Não publicar Setup nem pedir teste antes disso.



---

### 2026-12-31 — Best Part: alvo do seek, limites e validação do CI

**Estado do repositório**
- Fork: `mYagoSec/limusic`.
- Branch de trabalho: `work/continuity-handoff`.
- Commit de código validado nesta rodada: `50d73d53c773bde2b64850f455f787197d9e184d`.
- PR #1 permanece aberto como Draft, com destino a `dev`. Nenhum merge foi realizado.
- A atualização deste registro é documental; ela não altera o código coberto pelo commit acima.

**Commits desta unidade**
- `09bc7a9012749ab5df475375ac269db8df3130ba` — formatação Rust em `native/src/model.rs`, `native/src/ui/bar.rs` e `native/src/ui/theater.rs`, necessária para remover o erro de `cargo fmt --check (native)` no Windows.
- `31bd763c786986a8ec8bd17e50db909a519adc97` — corrige o alvo final do Best Part e adiciona os limites temporais.
- `50d73d53c773bde2b64850f455f787197d9e184d` — aplica exatamente a quebra de linha exigida pelo `rustfmt` em `crates/innertube/src/models/heatmap.rs`; nenhuma lógica foi alterada nesse commit.

**Implementação funcional**
- Arquivo funcional: `crates/innertube/src/models/heatmap.rs`.
- O cálculo de pico permanece compatível com a referência BitChord: identifica o centro do intervalo de amostra selecionado e aplica a antecipação de 800 ms usada pela prévia original. O alvo enviado à UI é, portanto, centro do pico menos 0,8 s; não é o início bruto do marcador.
- Rejeita o alvo quando fica antes de 20 s ou quando está a 10 s ou menos do final da faixa. Assim, só aceita alvos com pelo menos 20 s e mais de 10 s restantes.
- Mantidos o limiar de pico, suavização, baseline isotônica, descarte dos quatro últimos segmentos e comportamento de ausência de pico.
- Adicionados/ajustados testes para os valores sintéticos de Mr. Brightside (57,85 s) e Strobe (399,2 s), além de casos recusados antes de 20 s e dentro da guarda final de 10 s.
- Não foram adicionadas dependências, alterados arquivos Cargo, nem modificadas as rotas de rede, o cache, o transporte de áudio, GPUI, libmpv, UI, fila ou LoopPlayer.

**Validação automatizada — commit de código `50d73d5`**
- Workflow `Checks`, execução `52945133887`: **concluído com sucesso**.
  - `cargo fmt --all --check`: passou.
  - Scripts auxiliares do repositório: passaram.
  - `cargo test --all`: passou. No conjunto `limusic-core`, 525 passaram e 13 foram ignorados; nenhum falhou. Os demais conjuntos da suíte também terminaram sem falhas.
  - `cargo check -p player --examples`: passou.
  - `cargo clippy --all-targets`: passou; o workspace ainda emite avisos preexistentes. O aviso de `std::iter::repeat(...).take(...)` em `heatmap.rs` já existia no snapshot anterior e não foi introduzido nem alterado nesta unidade.
- Workflow `Native app`, execução `52945133767`: **em andamento no momento deste registro**.
  - Já passaram: preparação MSVC/libmpv, `cargo fmt --all --check (engine)`, scripts auxiliares, `cargo test --all (engine)`, `cargo check -p player --examples`, build do diagnóstico LoopPlayer, smoke MP4 local em software renderer, `cargo clippy --all-targets (engine)` e `cargo fmt --check (native)`.
  - A etapa atual é `cargo test (native)`. Testes de karaoke, builds nativos, verificação da tabela de importação, empacotamento e smoke do Setup ainda não devem ser declarados aprovados.
- A falha anterior de Native app no commit `7d35e3d` era `cargo fmt --check (native)` nos três arquivos listados acima. A tentativa no commit `31bd763` parou apenas em `cargo fmt --all --check` de engine por uma quebra de linha; esse formato foi corrigido no commit `50d73d5`. As duas falhas foram isoladas de testes de comportamento, que foram executados com sucesso na rodada `Checks` atual.

**Pendências — não declarar a Etapa 6 concluída**
- Aguardar o resultado final do workflow `Native app` `52945133767`, principalmente testes nativos/karaoke e os builds/empacotamento Windows.
- Validar respostas reais do endpoint WEB em 50 faixas (áudio e vídeo), conforme gate V9. Os testes sintéticos não substituem essa amostra.
- Executar validação visual e funcional no Windows físico: alinhamento do pill com Play/Pause, matriz de larguras/escala descrita em `PROJECT_DIRECTION_1.md`, seek real, hover, ocultação após uso e regressões de Theater.
- Os gates físicos do LoopPlayer continuam pendentes: V1/V2, GPU/hwdec, sessão prolongada, memória e 100 trocas. O smoke MP4 de CI usa software renderer e não aprova esses gates.
- Não publicar Setup nem pedir validação do usuário antes da conclusão dos gates automatizados e da preparação do pacote; não fazer merge do PR sem aprovação explícita.

**Próxima retomada**
1. Conferir o resultado final do workflow `Native app` `52945133767` no commit `50d73d5`.
2. Corrigir qualquer falha nova antes de avançar.
3. Com CI nativo verde, preparar a validação real do Best Part (V9) e a matriz manual de UI/seek no Windows. Manter a Etapa 6 aberta até essas validações terminarem.


---

### 2026-12-31 — Correção dos erros de compilação GPUI expostos por cargo test (native)

**Falha de validação identificada**
- Workflow `Native app` `52945133767`, no commit de código `50d73d53c773bde2b64850f455f787197d9e184d`, terminou com falha em `cargo test (native)`.
- Os testes da engine, o smoke do LoopPlayer e `cargo fmt --check (native)` haviam passado. A compilação do binário nativo em modo de teste revelou nove erros de borrow (`E0502`/`E0500`) em `native/src/ui/bar.rs` e um erro `E0599` em `native/src/ui/theater.rs`.
- Em `bar.rs`, o read guard de `self.playback.read(cx)` permanecia vivo até a leitura tardia de `pb.best_part`, atravessando chamadas de animação e listeners que precisam de acesso mutável a `cx`.
- Em `theater.rs`, `.on_hover` estava aplicado a um `Div` sem ID. No GPUI vendorizado, esse listener é fornecido a um elemento stateful, obtido com `.id(...)`; a API correta já era usada na própria barra de volume.
- O mesmo build revelou um binding `now` não utilizado no tratamento de `best-part`; era aviso, não uma das causas da falha.

**Correção enviada**
- Commit: `ffdb4b45c32af8dbbf7910c4b7cc436e5c60706e` — `fix(native): release playback read before interactive listeners`.
- `native/src/ui/bar.rs`: o valor opcional de Best Part é calculado junto do snapshot de Playback, antes dos callbacks/animações do restante do render. O layout posterior usa apenas o `Option<f64>`, permitindo encerrar o empréstimo de Playback antes das chamadas que necessitam de `cx` mutável.
- `native/src/ui/theater.rs`: a linha de seek recebe o ID estável `theater-seek-row-hover` antes de registrar `.on_hover`, respeitando a API do GPUI vendorizado.
- `native/src/model.rs`: o binding não utilizado foi substituído por `_`; o comportamento do evento não mudou.
- Nenhuma dependência, arquivo Cargo, engine de áudio, fila, crossfade, transporte InnerTube ou LoopPlayer foi alterado nesta correção.

**Validação do commit `ffdb4b4` — ainda em andamento neste registro**
- Workflow `Checks`: execução `52947575342`, no HEAD `ffdb4b45c32af8dbbf7910c4b7cc436e5c60706e`. Formatação, scripts auxiliares e preparação Windows/libmpv passaram; `cargo test --all` estava em execução. Ainda sem resultado final.
- Workflow `Native app`: execução `52947575317`, no mesmo HEAD. Preparação MSVC/libmpv, formatação da engine e scripts auxiliares passaram; `cargo test --all (engine)` estava em execução. Ainda sem resultado final.
- Não afirmar que os erros E0502/E0500/E0599 estão resolvidos até `cargo test (native)` compilar e terminar com sucesso no novo HEAD. Karaoke, builds, verificação de imports, Setup e smoke do instalador também permanecem pendentes desta rodada.
- A validação visual no Windows físico, os testes de hover/seek e a amostra real V9 de 50 faixas seguem pendentes, independentemente do resultado do CI.

**Próxima retomada**
1. Consultar os resultados dos workflows `52947575342` e `52947575317` no commit `ffdb4b4`.
2. Se `cargo test (native)` falhar, tratar apenas os erros efetivamente reportados e repetir a validação; não marcar os testes pulados como aprovados.
3. Com os dois workflows verdes, seguir para validação funcional/visual do Best Part no Windows e para a amostra real V9. Manter a Etapa 6 aberta até esses gates terminarem.


---

### 2026-12-31 — Checkpoint de CI no commit ffdb4b4

- `Checks`, execução `52947575342`, no commit de código `ffdb4b45c32af8dbbf7910c4b7cc436e5c60706e`: **concluída com sucesso**. Passaram `cargo fmt --all --check`, scripts auxiliares, `cargo test --all`, `cargo check -p player --examples` e `cargo clippy`.
- `Native app`, execução `52947575317`, no mesmo commit: continuava em `cargo test (native)` no momento do checkpoint. Já passaram preparação MSVC/libmpv, formatação da engine, scripts, `cargo test --all (engine)`, `cargo check -p player --examples`, build do diagnóstico LoopPlayer, smoke de MP4 em software renderer, clippy da engine e `cargo fmt --check (native)`.
- Nenhum resultado de `cargo test (native)`, karaoke, build nativo, import table, packaging ou smoke do Setup é declarado aqui; essas etapas ainda não haviam concluído.
- Próxima ação: obter o resultado de `cargo test (native)` em `52947575317`. Se passar, acompanhar o restante da pipeline até Setup; se falhar, ler o log e corrigir apenas o erro real.


---

### 2027-01-01 — Correção de tipo da linha de seek no Theater e nova validação

**Resultado do CI anterior**
- O workflow `Native app` `52947575317`, no commit de código `ffdb4b45c32af8dbbf7910c4b7cc436e5c60706e`, terminou com falha em `cargo test (native)`.
- As etapas anteriores passaram, incluindo `cargo fmt --check (native)`, testes e Clippy da engine, compilação dos exemplos e smoke local de MP4 do LoopPlayer em software renderer.
- O compilador não repetiu os erros de borrow E0502/E0500 nem o erro E0599 que motivaram `ffdb4b4`. A falha restante foi um único E0308 em `native/src/ui/theater.rs`: o ramo LIVE de `seek_row` retornava `Div`, enquanto o ramo com seek/hover retornava `Stateful<Div>` após receber o ID `theater-seek-row-hover`.

**Correção**
- Commit: `fd38b1e1534cbfc168e096eb5af9b7de28f69032` — `fix(native): normalize theater seek row element type`.
- Arquivo: `native/src/ui/theater.rs`.
- Os dois ramos da expressão condicional agora chamam `.into_any_element()`, uniformizando o resultado como `AnyElement`; o ramo com seek mantém o ID estável e seu listener `.on_hover`.
- A API foi confirmada no código vendorizado do GPUI, `native/vendor/gpui-fast/src/element.rs`: `IntoElement::into_any_element` converte elementos em `AnyElement`. Não houve mudança de dependências, lógica de áudio, fila, transporte, cache ou LoopPlayer.

**CI no commit `fd38b1e` — pendente neste registro**
- `Native app`, execução `53100931238`: iniciada em 2027-01-01; estava em andamento no momento deste registro.
- `Checks`, execução `53100931209`: iniciada em 2027-01-01; estava em andamento no momento deste registro.
- Não declarar `cargo test (native)`, karaoke, builds Windows, import-table check, NSIS Setup ou smoke do instalador aprovados até seus resultados reais.
- O PR #1 permanece aberto como Draft, contra `dev`; não fazer merge sem aprovação explícita.

**Pendências preservadas**
- Resolver qualquer falha reportada nos novos workflows e acompanhar a pipeline até o resultado final do Setup, sem ignorar etapas puladas.
- A validação visual/funcional no Windows físico, incluindo Theater, hover e seek, ainda não foi feita nesta rodada.
- Best Part V9 — amostra real de 50 faixas, cobrindo áudio e vídeo — continua pendente. Testes sintéticos não substituem esse gate.
- Os gates de hardware do LoopPlayer (matriz de quatro modos, sessão prolongada, memória/recursos e 100 trocas) continuam pendentes; smoke em CI não os aprova.
- Não declarar a Etapa 6 concluída nem publicar um Setup como release validado antes de fechar os gates aplicáveis.

**Próxima retomada**
1. Consultar `53100931238` e `53100931209` no commit `fd38b1e`.
2. Tratar exclusivamente eventuais erros novos, preservando mudanças isoladas.
3. Se a pipeline nativa completar com sucesso, verificar os artefatos e avançar para os testes físicos pendentes; manter a Etapa 6 aberta até lá.


### Nota documental — critério do alvo Best Part
- Em `docs/cloud-analysis/PROJECT_DIRECTION_1.md`, a linha que dizia “início do trecho de pico” foi corrigida em 2027-01-01. A referência BitChord e a implementação usam o **centro do segmento de amostra com maior residual menos 0,8 s**; não o início bruto do marcador.
- Essa alteração apenas remove uma contradição documental. Não altera o algoritmo, os testes ou o transporte.


### Nota documental — comentários de privacidade e borrow (2027-01-01)
- Corrigido o comentário de `InnerTube::heatmap` em `crates/innertube/src/endpoints.rs`: `post_youtube_web` não envia Visitor ID, cookies ou cabeçalhos de autenticação. O comentário anterior afirmava erroneamente que um visitor token público era enviado.
- Corrigido o comentário em `native/src/ui/bar.rs`: o snapshot de Best Part antecipa o último uso de `Playback`, permitindo que o borrow de `cx` termine antes da construção dos listeners/animações; não se deve manter o borrow vivo.
- São correções de comentários, sem mudança de comportamento. Commit intencionalmente marcado `[skip ci]`; a validação de código funcional segue nos workflows do commit `fd38b1e`.


---

### 2027-01-01 — Checkpoint de CI e formatação do seek row do Theater

**Workflow Checks — commit funcional `fd38b1e1534cbfc168e096eb5af9b7de28f69032`**
- Execução `53100931209`: **concluída com sucesso**.
- `cargo fmt --all --check`, scripts do repositório, `cargo test --all`, `cargo check -p player --examples` e `cargo clippy` terminaram sem falhas.
- A suíte registrou 986 testes aprovados, 14 ignorados e zero falhas (somando os resultados dos binários exibidos no log). Clippy mantém avisos existentes; a etapa completou com sucesso.

**Workflow Native app — commit funcional `fd38b1e`**
- Execução `53100931238`: terminou com falha em `cargo fmt --check (native)`, não em compilação nem em teste de comportamento.
- Passaram antes da falha: configuração Windows/MSVC/libmpv, `cargo fmt --all --check (engine)`, scripts, `cargo test --all (engine)`, `cargo check -p player --examples`, build do diagnóstico LoopPlayer, smoke MP4 local em software renderer e Clippy da engine.
- O smoke executou o fixture local por cinco segundos, entregou 23 frames e encerrou/liberou o renderer. Métricas daquele processo diagnóstico: média de CPU amostrada 1,2% de um núcleo, pico de working set 27,5 MiB e working set após liberar o renderer 20,4 MiB. É apenas smoke de software renderer; não substitui V1/V2 no computador físico.
- A única diferença indicada por rustfmt estava no ramo LIVE de `seek_row` em `native/src/ui/theater.rs:1128`: a cadeia curta com `.into_any_element()` precisava ser quebrada em múltiplas linhas. Por isso `cargo test (native)`, karaoke, builds Windows, import-table, pacote e smoke do Setup foram pulados; não os declarar aprovados.

**Correção de formatação**
- Commit: `92e9e3345822a90c463e2506921992b4a6efdd4c` — `style(native): apply rustfmt to theater seek row`.
- Apenas formata a construção do ramo LIVE conforme a saída literal de `cargo fmt --check`; o elemento e comportamento permanecem iguais.
- A validação seguinte deve partir deste commit. Nenhuma outra lógica foi alterada.

**Estado e próximos gates**
- Os workflows precisam ser confirmados novamente no commit `92e9e3`; não presumir que a formatação corrigida conclui os testes nativos.
- Quando `cargo test (native)` passar, acompanhar karaoke, `limusic-login`, `limusic-native`, import table, NSIS Setup e smoke completo do instalador.
- PR #1 continua Draft e sem merge. Não publicar Setup como release validado.
- Permanecem pendentes: Best Part V9 em 50 faixas e testes de layout/seek no Windows; LoopPlayer V1/V2 físico, soak e 100 trocas.


### 2027-01-01 — Ajuste final de comentário do endpoint heatmap
- Removido o fragmento duplicado/incompleto “The WEB” do comentário de `InnerTube::heatmap` em `crates/innertube/src/endpoints.rs`. A descrição agora informa corretamente que a solicitação usa contexto público mínimo, sem cookies, Visitor ID ou credenciais.
- Commit documental/comentário: `6828d07377e1b60868d858cd2a15f711151f8fb4` — `docs: tidy anonymous heatmap endpoint comment [skip ci]`. Nenhuma lógica foi alterada.
- Os workflows correntes continuam validando o commit funcional `92e9e3345822a90c463e2506921992b4a6efdd4c`: Checks `53101784079` e Native app `53101784092`. No instante deste registro, ambos estavam na etapa `cargo test --all` da engine, sem falhas reportadas.


### 2027-01-01 — Conferência do crédito de tempo ouvido em seeks
- Em `crates/core/src/state.rs`, `AppState::user_seek` aplica o seek normal do player; o próximo tick de posição chega a `hear()`.
- `hear()` só soma tempo ouvido quando o delta entre ticks é positivo e menor que 2 segundos, o player está tocando e não há crossfade. Um seek do Best Part que aparece na interface fica a mais de 3 segundos da posição atual; portanto, o salto de posição não credita o trecho pulado ao tempo ouvido usado pelo scrobbling local.
- Isso confirma a proteção existente no código, mas não substitui o teste manual de Last.fm/ListenBrainz previsto na matriz de validação. Não marcar o item “Best Part não conta o trecho pulado” como validado em execução real até testar o comportamento no Windows.


---

### 2027-01-01 — Theater: liberação do borrow imutável do tema

**Falha observada no Windows CI**
- Workflow `Native app` `53101784092`, commit de código `92e9e3345822a90c463e2506921992b4a6efdd4c`, chegou a `cargo test (native)` após passar as etapas anteriores (engine, exemplos, LoopPlayer diagnostic/smoke, Clippy e formatação nativa).
- A compilação de testes nativos terminou com quatro erros `E0502` em `native/src/ui/theater.rs` (linhas 1023, 1181, 1231 e 1266). A causa comum era `let theme = cx.theme()`: a referência imutável permanecia viva porque a closure do botão Best Part ainda capturava `theme.primary_foreground` em uma seção posterior do render. Isso impedia chamadas que precisam de `cx` mutável (callbacks, animações e controles).
- Os testes de karaoke, builds, import-table, pacote e smoke do instalador foram pulados em consequência da falha; não são aprovados por essa execução.

**Correção**
- Commit: `f8b5f7781b3c4d7f189b373efd8abc61e4206e15` — `fix(native): use copied foreground in theater Best Part pill`.
- `native/src/ui/theater.rs`: `primary_foreground` passa a ser copiado junto com `primary`, `background`, `foreground` e `muted_foreground` no snapshot inicial do tema. A closure do Best Part usa a cópia, e não a referência `theme`; assim o borrow de `cx.theme()` pode terminar antes das chamadas que mutam `cx`.
- Nenhuma dependência, transporte, engine de áudio, fila, cache ou lógica do Best Part foi alterada.

**Validação seguinte**
- `Checks` `53103545102` e `Native app` `53103545087` foram iniciados no commit `f8b5f77`. A pipeline deve confirmar esta correção antes de se declarar compilação nativa aprovada.
- PR #1 continua Draft, aberto contra `dev`, sem merge.
- Persistem os gates manuais: UI/seek do Best Part no Windows, amostra V9 real de 50 faixas e testes físicos V1/V2/soak/100 trocas do LoopPlayer.


---

### 2027-01-01 — Theater: liberar o borrow de Playback antes dos controles

**Resultado do CI do commit `f8b5f77`**
- `Checks` `53103545102`: sucesso. 986 testes aprovados, 14 ignorados, zero falhas; formatação, testes de workspace, exemplos e Clippy concluíram.
- `Native app` `53103545087`: falha em `cargo test (native)`; as etapas anteriores passaram, incluindo engine, exemplos, Clippy, formatação nativa, build e smoke MP4 local do LoopPlayer em software renderer.
- O erro continuou em quatro `E0502` em `native/src/ui/theater.rs`, linhas 1028, 1186, 1236 e 1271. A origem não era mais `cx.theme()`: era `let pb = self.playback.read(cx)`, cujo último uso ainda estava na expressão tardia que construía o Best Part (`pb.best_part`, `pb.best_part_at` e `pb.song_secs()` perto da linha 1274). Isso mantinha o borrow imutável ativo sobre chamadas de UI que necessitam de `cx` mutável.
- Karaoke, builds finais, import-table, empacotamento e smoke do instalador foram pulados; não declarar essas etapas aprovadas.

**Correção**
- Commit funcional: `61246f59f93b2066ab00c597c3fb83ef7131c59d` — `fix(native): snapshot theater Best Part before interactive callbacks`.
- Arquivo: `native/src/ui/theater.rs`.
- O cálculo de `best_part` foi movido para logo depois do snapshot inicial do estado de Up Next, antes de `motion::follow`, callbacks e controles. Os únicos usos do `Playback` local agora terminam nesse snapshot; o layout posterior recebe apenas `Option<f64>`.
- A leitura antecipada conserva o mesmo critério: seleção múltipla esconde a pílula; o alvo só aparece se novo (12 s) ou durante hover e se estiver a mais de 3 s da posição atual.
- Nenhuma lógica do player, fila, seek, crossfade, transporte, cache, dependência ou LoopPlayer foi alterada.

**Nova validação**
- `Checks` `53105002645` e `Native app` `53105002658` foram iniciados no commit `61246f5`. Ambos estavam em andamento no momento deste registro.
- A nova pipeline precisa confirmar `cargo test (native)` antes que karaoke, build Windows, import table, NSIS Setup e smoke do instalador possam ser considerados aprovados.
- PR #1 continua Draft, aberto contra `dev`, sem merge.

**Pendências preservadas**
- Best Part V9 com 50 faixas reais (áudio e vídeo), resposta real do YouTube e regressões de UI/seek no Windows.
- Testes visuais Theater/barra (novas e clássicas, layouts, hover e frame probes) no Windows físico.
- LoopPlayer V1/V2 físico: quatro combinações de render/decodificação; depois soak de 60 minutos, memória/CPU/GPU, 100 trocas e liberação de recursos.
- Não declarar Etapa 6 concluída nem publicar Setup como release validado antes de fechar os gates manuais aplicáveis.


---

### 2027-01-01 — CI Windows concluída no commit funcional 61246f5

**Estado verificado no fork**
- Branch de trabalho: `work/continuity-handoff`.
- Commit funcional validado: `61246f59f93b2066ab00c597c3fb83ef7131c59d` — `fix(native): snapshot theater Best Part before interactive callbacks`.
- Antes deste registro, o HEAD da branch era `24d6266d53220e5f86e5e7bea739322d1cac5edc`, um commit documental descendente do código validado.
- PR #1 continua aberto como Draft, de `work/continuity-handoff` para `dev`, sem merge. A branch está 196 commits à frente e 0 atrás de `dev`; isso não autoriza merge nem substitui revisão.
- O workflow `Checks` (`53105002645`) e `Native app` (`53105002658`) concluíram com sucesso para o commit funcional `61246f5`.

**Resultados comprovados**
- `Checks`: formatação da engine, scripts do repositório, `cargo test --all`, `cargo check -p player --examples` e Clippy concluíram sem falhas. Os logs somam 986 testes aprovados, 13 ignorados e zero falhas; Clippy ainda imprime avisos.
- `Native app`: `cargo fmt --all --check (engine)`, scripts, testes da engine, exemplos, Clippy, `cargo fmt --check (native)`, `cargo test (native)`, testes de karaoke, builds `limusic-login` e `limusic-native`, verificação da import table e packaging concluíram com sucesso.
- A suíte nativa registrou 366 aprovados, zero falhas. Karaoke registrou 86 aprovados, zero falhas.
- O diagnóstico LoopPlayer de CI compilou e rodou o fixture MP4 local por cinco segundos com `--renderer software --hwdec off`; entregou 22 frames e encerrou/liberou o renderer. O último frame reportado era 64×64; o pico de working set foi 27,7 MiB e, após liberar o renderer, 20,6 MiB. Isso é somente smoke de inicialização/ciclo de vida em software renderer, não benchmark de GPU, não valida V1 e não valida V2.
- O job `windows-setup` gerou `limusic-native-setup.exe`. O job `windows-installer-smoke` instalou o Setup silenciosamente, validou carregamento das dependências, executou o self-check e desinstalou; passou também a verificação de que o botão Kill encerra apenas o processo do fork e preserva o processo upstream de mesmo nome, e que registros/canaries e dados upstream permanecem intactos.
- Artefato da execução: `limusic-native-windows-setup`, ID `18389056744`, digest ZIP SHA-256 `e0242e2fa09c4a98ee8c96a93a27666597109436a0f7eb5ee72ba86dd7a1c734`, expiração `2027-01-15T07:44:11Z`. O ZIP contém um único arquivo, `limusic-native-setup.exe` (75.988.534 bytes). A expiração do artefato não é uma release.
- Os workflows exibem avisos de Clippy e avisos de toolchain/actions; nenhum deles causou falha nesses jobs. Não foram removidos nesta unidade, pois não são necessários para corrigir a regressão de compilação que motivou `61246f5`.

**Código conferido após a CI**
- `native/src/ui/best_part.rs`, `native/src/ui/bar.rs`, `native/src/ui/theater.rs`: controle compartilhado e integrado ao transporte principal e Theater; o cálculo de Theater agora termina antes dos callbacks que precisam de `cx` mutável.
- `crates/innertube/src/models/heatmap.rs`: parser tolerante a wrappers do `macroMarkersListEntity`, baseline não crescente, suavização, descarte da subida final e alvo no centro do marcador menos 0,8 s; testes sintéticos cobrem Mr. Brightside, Strobe, duração incompatível e ausência de pico.
- `crates/core/src/moments.rs`, `crates/core/src/state.rs`, `crates/core/src/db.rs`: consulta após cinco segundos efetivamente em estado de reprodução, bloqueios de sessão privada/local/live/episódio/guest/remote, revalidação de identidade após resposta, erros de rede sem cache negativo, cache positivo de 30 dias/negativo de 7 dias com limite de 5.000 itens.
- O CI confirma os testes automatizados e compilação desse código; não confirma a precisão do algoritmo sobre respostas atuais de 50 faixas reais nem a interação no Windows físico.

**Pendências que continuam abertas**
- Best Part V9: validar resposta real em uma amostra de 50 faixas (áudio e vídeo), sem substituir esse gate pelos testes sintéticos.
- Best Part UI/seek: alinhamento, visibilidade, hover, seleção múltipla, seek real e regressões no Windows físico; testar também que o trecho pulado não é creditado indevidamente ao scrobbling Last.fm/ListenBrainz.
- Theater/barra: comparação visual nas variantes/layouts aplicáveis, resoluções, escalas/zoom e idiomas, além de frame probe. Não foi executada nesta rodada.
- LoopPlayer V1: executar no Windows físico as quatro combinações do script (`OpenGL + auto-safe`, `OpenGL + off`, `software + auto-safe`, `software + off`), 60 s cada, recolher FPS entregue, maior intervalo, CPU/RAM e memória/utilização GPU via Gerenciador de Tarefas.
- LoopPlayer V2: confirmar loop contínuo sem stutter/black frame na renderização real. Depois dos gates V1/V2, ainda faltam soak de 60 minutos, observação de recursos e 100 trocas/liberações.
- Não declarar Etapa 6 concluída; não iniciar Providers/Animated Artwork que dependam das portas V1/V2; não publicar o Setup como release validado.

**Próximo ponto de retomada**
1. Usar o Setup desta execução apenas como build de teste Windows.
2. No Windows físico, executar o `Test-LoopPlayer.ps1` instalado junto ao app, com um vídeo local, usando os quatro modos de 60 segundos (o padrão do script). Enviar o relatório `Limusic-LoopPlayer-*.txt` e anotar GPU/driver e o que o usuário observou no Gerenciador de Tarefas.
3. A partir das medições, decidir se `auto-safe`/OpenGL é seguro ou se o backend deve escolher software/decoding alternativo; não escolher por suposição.
4. Em seguida, fechar a validação Best Part V9/UI/seek no Windows. Só então atualizar os gates e escolher a próxima etapa de produto.


---

### 2027-01-01 — Best Part: corrigir consulta, cache e apresentação

**Relato do Windows físico**
- O usuário confirmou que o botão não aparecia em nenhuma das faixas testadas. O diagnóstico LoopPlayer informado separadamente: OpenGL + auto-safe e OpenGL + software decode falharam sem frame em 30 s; os dois modos software entregaram aproximadamente 30 FPS e liberaram o renderer. LoopPlayer continua separado desta correção.

**Causas e correções**
- A identidade WEB usada na consulta pública do YouTube estava com User-Agent Firefox. O perfil WEB agora usa desktop Chromium, alinhado à identidade WEB usada pela implementação de referência BitChord; o client ID e a versão mantêm-se explícitos.
- Resposta sem entidade de heatmap (incluindo resposta WEB incompleta ou alterada) não é mais persistida como resultado negativo por sete dias. Só um gráfico parseado, que não tenha pico válido, pode criar cache negativo.
- Migração lookup_version: remove uma vez os registros negativos legados, potencialmente produzidos por respostas incompletas; preserva alvos positivos anteriores. Novos registros são gravados com versão 1.
- O controle não expira após 12 segundos. Continua disponível até o alvo ser alcançado (margem de 3 s), ser descartado ou a faixa mudar. O evento de posição agora notifica as views quando o modelo limpa o alvo.
- A barra normal mantém a pílula compacta acima dos controles. O Theater passa a exibir a apresentação maior sobre a própria capa, ancorada na borda inferior, em vez de acima do Play/Pause.

**Testes adicionados**
- Identidade WEB: client ID 1 e Chromium UA.
- Parser: dois gráficos reais públicos (Mr. Brightside e Strobe, capturados no código de referência BitChord) além dos testes sintéticos existentes.
- Ainda é obrigatório confirmar resposta WEB ao vivo, 50 faixas reais, layout/seek no Windows e regressões de scrobbling. CI não substitui a validação física.

**Estado**
- Implementação commitada na branch de trabalho work/continuity-handoff; PR #1 continua Draft para dev, sem merge.
- Não declarar o Best Part validado até a CI e uma demonstração funcional em música real no Windows.


### 2027-01-01 — Best Part: live YouTube smoke diagnostic

- Added an opt-in ignored integration test that sends the anonymous WEB `/next` request to two public uploads with known replay graphs (Mr. Brightside and Strobe), then separately checks HTTP success, presence of the heatmap entity, parser success, duration match, and expected target range.
- Added the test as a non-blocking diagnostic step in the Windows native workflow. Hosted-runner egress/rate limits can make the endpoint unavailable; such a network restriction must be reported as inconclusive, not as a product failure or a successful test.
- The regular unit test also verifies the request never sends account cookies, authorization, or visitor ID.


### 2027-01-01 — Best Part: never resurface after the target

- Tightened the late-response guard in core to reject a target whenever playback is already at or beyond its three-second lead-in.
- Playback model now clears a suggestion on reaching that lead-in, and rejects a delayed event if the position has already passed it.
- Normal player and Theater rendering now require the suggested point to still be ahead of the current position; a late/stale target can no longer reappear after the listener passes it.
- Added regression tests for a delayed event arriving after the target and a position update that passes the target.


### Regra obrigatória para toda entrega de Setup/build instalável

Sempre que um Setup, instalador ou build executável for enviado ao responsável, a mensagem de entrega e este handoff devem acompanhar o arquivo com um roteiro de teste explícito. Nunca enviar somente o link, dizer genericamente “teste o Setup” ou apresentar a aprovação da CI como prova de que a interface funciona.

Cada entrega precisa informar:
1. **Identificação:** nome exato do arquivo, versão/commit/branch, plataforma e hash/tamanho quando disponíveis.
2. **O que está dentro:** executáveis, bibliotecas, ferramentas auxiliares e scripts instalados; separar o que é novo nesta versão do que já existia.
3. **O que mudou:** funcionalidades implementadas nesta build, com localização na interface e comportamento esperado.
4. **Como testar:** passos numerados e concretos, incluindo pré-condições, onde clicar/abrir, o que reproduzir, quanto esperar e qual resultado observar.
5. **Critério de aprovação:** o que comprova que cada item passou; quando relevante, incluir faixas/tempos/valores esperados.
6. **Limites e pendências:** o que não foi implementado, o que não se aplica a determinado cenário e o que CI não validou.
7. **Retorno útil:** pedir apenas as evidências necessárias quando um teste falhar (faixa, modo normal/Theater, ponto da reprodução, mensagem/log/captura pertinente).

A documentação precisa registrar o mesmo roteiro para a build específica entregue, de forma que outra conversa consiga continuar sem redescobrir o conteúdo do instalador. Não declarar um recurso “funcional no Windows” apenas porque compilou ou passou testes de unidade/CI.

### Roteiro de teste da entrega Windows — Setup 6ce2d832

**Arquivo entregue**
- Nome: `limusic-native-setup.exe`.
- Build: `mYagoSec/limusic`, branch `work/continuity-handoff`, commit `6ce2d832b7ec7ec5a8373eedbec63b07d0baf691`.
- Plataforma: Windows x64; instalador NSIS por usuário (não requer instalação global como administrador).
- SHA-256 do Setup: `8e795cbc6827585ef7644df882233dae895c498b42a67f3800a60feca0dcc9a1`; tamanho: 76.006.487 bytes.
- Artifact de CI: `limusic-native-windows-setup`, ID `18396063953`, run `53124608718`; o ZIP de CI contém somente o Setup e tem SHA-256 `87e10a7cf2ed1159c065b6a4abb811028c184b0af7a1c6a3a44ebe97395c1c63`.

**Conteúdo instalado pelo NSIS**
- `limusic-native.exe`: aplicativo desktop nativo do fork, incluindo as alterações de Best Part descritas abaixo e as funcionalidades já existentes da base.
- `limusic-login.exe`: componente de login usado pelo aplicativo.
- `limusic-loop-test.exe` e `Test-LoopPlayer.ps1`: ferramenta/script de diagnóstico do LoopPlayer já existente no projeto; é independente do Best Part e não é necessário executar esse diagnóstico para testar a nova funcionalidade desta entrega.
- `libmpv-2.dll` e runtimes Visual C++ (`vcruntime140*.dll`, `msvcp140*.dll`).
- Atalho próprio no Menu Iniciar, pasta `%LOCALAPPDATA%\\Programs\\Limusic mYagoSec`, registro de desinstalação e protocolo próprio `limusic-myagosec://`. Não substitui nem desinstala a instalação upstream do LiMusic.
- Se o executável do fork estiver aberto durante a atualização, o Setup oferece **Kill Limusic and continue**. O comando limita o encerramento ao caminho do executável instalado pelo fork; a CI confirmou que outro processo upstream com o mesmo nome é preservado.

**Funcionalidade nova desta entrega: Best Part (trecho mais repetido)**
- Consulta o heatmap público de “Mais repetidos” do YouTube usando identidade WEB anônima. Não usa cookies da conta, Authorization nem Visitor ID para essa consulta.
- A consulta só começa depois de cinco segundos de reprodução efetivamente ouvida da faixa; não é simplesmente cinco segundos desde que a música foi selecionada.
- Quando existe um gráfico utilizável e compatível com a duração da faixa, o app calcula o alvo e apresenta uma pílula clicável.
- No player normal, a pílula é compacta e fica acima dos controles de transporte.
- No Theater, a pílula é maior e aparece sobre a arte/capa, alinhada ao centro na borda inferior.
- Clicar na pílula executa `user_seek` para o alvo calculado. A sugestão some ao ser usada, quando faltam três segundos para alcançar o alvo, quando ele passa ou quando a faixa muda; uma resposta atrasada não deve fazer a pílula reaparecer.
- O recurso é ligado por padrão; a configuração `best_part=false` o desativa.
- Não aparece em arquivos locais, transmissões ao vivo, sessão privada, podcasts/episódios, convidados ou reprodução remota; também não aparece se o YouTube não fornecer um heatmap aproveitável, se a duração não corresponder ou se não houver um pico válido. Portanto, ausência em uma faixa qualquer não prova falha isoladamente.

**Teste manual solicitado no Windows**
1. Instalar/atualizar com este `Setup.exe`. Se o fork estiver aberto, confirmar que o Setup oferece **Kill Limusic and continue**; usar o botão e seguir com a instalação. Se não estiver aberto, a página pode ser pulada. O teste automatizado de CI já cobriu instalação, mas este passo confirma o fluxo na máquina de destino.
2. Abrir **Limusic (mYagoSec)** pelo Menu Iniciar e iniciar uma faixa normal do YouTube Music — não arquivo local, live, podcast ou sessão privada. Deixar tocar continuamente por pelo menos cinco segundos; a consulta pode levar mais tempo dependendo da resposta de rede.
3. Primeiro caso de referência: pesquisar e tocar **The Killers — Mr. Brightside**. O smoke test ao vivo da CI usou o vídeo YouTube ID `m2zUrruKjDQ`, duração de gráfico 223 s e alvo de referência em aproximadamente **58,30 s**. Confirmar se a pílula compacta aparece acima dos controles antes desse ponto.
4. Clicar em **Best Part**. Resultado esperado: a linha do tempo salta para aproximadamente 58 s, perto do início do trecho mais repetido. A pílula deve desaparecer depois de usada.
5. Testar o Theater com uma faixa elegível cujo Best Part já foi carregado: abrir o Theater antes de chegar ao alvo. Resultado esperado: pílula maior sobre a parte inferior da capa. Clicar nela também deve fazer seek ao mesmo ponto.
6. Testar a limpeza: trocar para outra faixa antes de clicar e confirmar que a sugestão da faixa anterior desaparece. Numa reprodução em que o alvo seja alcançado/passe, confirmar que a pílula não reaparece.
7. Caso Mr. Brightside não retorne o mesmo vídeo/ID pela busca da conta ou não mostre botão, repetir com **deadmau5 — Strobe**. A smoke CI usou ID `9P5gQXslrR0`, gráfico 635 s e alvo de referência em aproximadamente **402,43 s**. A comparação exata depende de o app resolver para esse mesmo upload/versão e de o YouTube ainda disponibilizar o gráfico.

**O que a CI desta build comprovou**
- O teste ao vivo consultou com sucesso os dois vídeos de referência e extraiu os alvos 58,30 s e 402,43 s.
- A suíte nativa passou com 368 testes; Karaoke com 86; os testes da engine passaram; formatação nativa, builds Windows x64, verificação da import table, criação do NSIS Setup e smoke de instalação/self-check/desinstalação passaram.
- Os testes de modelo cobrem evento atrasado, limpeza depois do alvo e limpeza ao trocar de faixa.
- O smoke do instalador validou a ação Kill por caminho exato e preservação do upstream.

**O que ainda NÃO está comprovado e precisa do teste físico**
- A aparição real da pílula no player normal e no Theater da máquina do responsável.
- O clique e seek real no app interativo, incluindo estabilidade visual e posição correta.
- A resolução da busca do app para exatamente os IDs utilizados na smoke da CI. Os tempos de referência só são comparáveis quando o mesmo upload é tocado.
- A amostra ampla V9 de 50 faixas reais (áudio e vídeo), teste do crédito de tempo ouvido/scrobbling e regressões de Theater/seek.
- Os testes físicos independentes do LoopPlayer: quatro modos de renderização/decodificação, soak de 60 minutos e 100 trocas/liberações. O script acompanha o Setup, mas não foi executado nesta etapa pelo teste de Best Part.
- Esta entrega **não** adiciona ainda Animated Artwork, Artist Hero Video, provedores Apple/Tidal/Spotify, nem representa validação completa de vidro/blur ou de todos os caminhos de reprodução do aplicativo.

**Como relatar um resultado**
- Se o botão aparecer e o seek funcionar, informar se passou no player normal e no Theater, e se a posição ficou próxima ao alvo.
- Se não aparecer, informar título/artista, modo (normal ou Theater), quanto tempo ficou tocando sem pausa, se era áudio ou vídeo e se a sessão era privada/guest/remota. Não limpar cache nem apagar dados do app para este teste.
- Se aparecer, mas o clique não mover a reprodução, informar o tempo antes e depois do clique e enviar log/captura relevante. Não marcar como aprovado só porque a pílula foi desenhada.


---

## Incidente crítico — Best Part ausente no Setup 6ce2d832 (01/01/2027)

### Resultado do teste do responsável
O responsável instalou a build 6ce2d832 e confirmou que o restante da reprodução funciona normalmente, mas **nenhum botão/pílula Best Part aparece**, nem no player normal. A configuração best_part estava ligada; ele também desligou e ligou novamente e continuou sem botão. Isso reprova a entrega de Best Part dessa build. Não considerar o recurso validado em Windows.

A smoke CI anterior só demonstrou que a API WEB pública devolveu heatmaps e que o parser calculou pontos para dois IDs fixos. Ela **não** verificou o ID que o aplicativo de fato escolhe ao reproduzir Mr. Brightside, nem a passagem do evento até uma UI real. Os números da smoke, por si só, nunca deveriam ter sido apresentados como prova de que o botão funcionaria no app do responsável.

### Causas concretas encontradas na revisão do código
1. A busca de Best Part consultava somente o video_id atualmente reproduzido. O modelo SongItem também pode ter uma contraparte pareada Song/Video, conhecida pelo YouTube /next; essa outra versão pode ser a que possui o gráfico público de “Mais repetidos”. A consulta original não tentava esse ID.
2. Desligar Best Part fazia a tarefa em andamento sair, mas deixava a chave de deduplicação marcada. Ligar novamente só gravava a preferência; não agendava nova consulta para a faixa atual. O usuário relatou explicitamente o teste off/on, portanto esse defeito é relevante e confirmado.
3. Não havia registro suficiente para diferenciar “nenhum heatmap compatível”, “consulta cancelada”, “alvo publicado” e “evento aplicado pela UI”.

### Correções preparadas na branch de continuidade
- refresh_best_part agora tenta primeiro o ID ativo e depois a contraparte conhecida, mantendo a validação de duração para não usar indiscriminadamente o tempo de outro corte.
- Para contas autenticadas, aguarda até cinco segundos (em intervalos de 250 ms) pela contraparte que a consulta paralela de /next ainda pode aprender; troca de faixa/cancelamento continua protegida por geração e identidade.
- Ao ligar novamente a opção, refresh_best_part_for_current rearma a consulta da faixa atual sem obrigar o usuário a trocar de música.
- Foram acrescentados logs no lado da busca e no bridge nativo: tentativa, IDs consultados, motivos de descarte, alvo encontrado/publicado, evento recebido e resultado de Playback.apply.
- Foram adicionados testes unitários para a ordem de tentativa da contraparte e eliminação de IDs vazios/duplicados.
- O destino ativo permanece na branch work/continuity-handoff. Nenhuma alteração foi feita em dev ou main; PR #1 continua Draft e não foi mergeado.

### Estado da validação da correção
- Código atual inclui os commits de correção e instrumentação; último commit no momento desta anotação: 3ad6382cb6365b554026a0a2593d3e4a3bbe035c.
- A primeira CI desse conjunto encontrou exclusivamente diferenças de formatação Rust; os trechos foram corrigidos. A execução para o commit atual precisa terminar com Checks + Native app + Setup + installer smoke antes de qualquer entrega.
- Ainda não há prova de que a pílula foi renderizada em uma sessão Windows real. Os novos logs servirão para classificar o próximo resultado:
  - sem log de início: gatilho/guardas de reprodução;
  - consulta dos IDs sem heatmap compatível: cobertura/contraparte/duração/API;
  - “Best Part publishing target” sem “Native UI received”: transporte de evento;
  - “Native UI received” com applied=false: identidade do vídeo ou validação do modelo;
  - applied=true com alvo: investigar a camada visual/posicionamento/oclusão da barra.
- Não pedir ao responsável que reinstale o Setup antigo 6ce2. A próxima entrega só deve acontecer quando houver um novo Setup gerado do commit validado, com conteúdo e roteiro de teste próprios descritos na mensagem e neste arquivo.

### Escopo não incluído nesta correção
- **Spotify Canvas / Animated Artwork não está incluído e não foi implementado** por esta build.
- O foco imediato permanece corrigir e validar Best Part ponta a ponta; não declarar a funcionalidade entregue até a pílula aparecer e o seek funcionar no app Windows.

---

## Setup corretivo Best Part — commit f5a0766 (02/01/2027)

### Artefato de entrega
- Arquivo: `limusic-native-setup.exe`.
- Código incluído: commit `f5a0766ea7f64daf816cba4af7f11fb700be342b` da branch `work/continuity-handoff`.
- Plataforma: Windows x64; Setup NSIS por usuário.
- Artifact GitHub Actions: `limusic-native-windows-setup`, ID `18431203346`, run `53210967829`.
- ZIP do artifact: `limusic-native-windows-setup-f5a0766.zip`, 76.063.115 bytes; SHA-256 `05d4bac23cdc8f3aed4ff4d718c4ef91beabcfea726c752203e858fede1b7bc1`.
- Executável extraído: 76.054.602 bytes; SHA-256 `d464f8e3a668a38a7c3484a822e551db6e6923aefed85949acea98b6c35b6cfe`.
- O ZIP contém somente `limusic-native-setup.exe`. O arquivo foi baixado do artifact ID acima, extraído e verificado localmente por tamanho, tipo PE/NSIS e SHA-256.

### Validação automatizada desta build
- Checks run `53210967812`: sucesso, 13/13 etapas.
- Native app run `53210967829`: sucesso.
- Engine/innertube: 266 testes passaram na suíte de innertube; 527 passaram na suíte core; demais crates aplicáveis também passaram. Native desktop: **368 passaram**; Karaoke: **86 passaram**.
- `cargo fmt --all --check`, formatação nativa, Clippy e verificação de exemplos passaram.
- Live YouTube WEB smoke passou no mesmo commit: Mr. Brightside (`m2zUrruKjDQ`) gráfico de 223 s, pico `58.30 s`; Strobe (`9P5gQXslrR0`) gráfico de 635 s, pico `402.43 s`.
- Windows x64 compile, import table, empacotamento, geração do Setup e artifact upload passaram.
- Installer smoke passou: o Kill atinge somente o caminho exato do executável do fork; o Setup instala e faz self-check; a desinstalação remove somente registros/arquivos do fork e preserva upstream canaries e dados do usuário.

### O que mudou em relação à build rejeitada 6ce2
- Consulta agora tenta o video ID ativo e a contraparte Song/Video conhecida, validando duração antes de aceitar um alvo.
- Para conta autenticada, pode esperar até cinco segundos para a consulta paralela de `/next` preencher a contraparte.
- Reativar Best Part na configuração rearma a consulta da faixa atual, sem depender de trocar de música.
- Logs agora registram o início/skip/cancelamento da consulta, IDs consultados, gráfico encontrado ou incompatível, publicação do alvo e recepção/aplicação do evento pela UI nativa.

### Teste manual focado — prioridade máxima
**Pré-condições:** usar a instalação `Limusic (mYagoSec)` atualizada por este Setup; sessão normal (não privada, guest ou remota); faixa normal do YouTube Music (não local, live ou podcast); Best Part habilitado.

1. Instalar `limusic-native-setup.exe`. Se o fork estiver aberto, usar o botão `Kill Limusic and continue` quando ele for oferecido; o fluxo automatizado desta versão confirmou que o processo upstream com o mesmo nome não é encerrado.
2. Abrir Limusic pelo Menu Iniciar e reproduzir **The Killers — Mr. Brightside** desde o começo, deixando tocar continuamente. Não é necessário abrir o Theater primeiro.
3. A busca começa após cinco segundos de áudio efetivamente ouvido e pode precisar de alguns segundos adicionais para a resposta do YouTube. Antes de alcançar o pico (cerca de 58 s somente se a reprodução corresponder ao mesmo ID da smoke), deve aparecer a pílula compacta **Best Part** acima dos controles do player normal.
4. Clicar na pílula. Critério de aprovação: a reprodução salta para perto do pico calculado e a pílula some após ser usada.
5. Enquanto um alvo ainda estiver disponível, abrir Theater. Critério visual: a pílula maior aparece sobre a borda inferior central da capa; clicar também deve fazer seek para o mesmo ponto.
6. Desligar e ligar novamente Best Part nas configurações sem trocar a faixa. A busca da faixa atual deve ser rearmada; observar a pílula antes de alcançar o alvo.
7. Trocar de faixa e confirmar que a sugestão anterior desaparece.

### Diagnóstico obrigatório caso o botão continue ausente
- Não limpar cache, não apagar AppData e não reinstalar a build antiga.
- Reproduzir uma faixa elegível desde o começo por pelo menos 15 segundos e anotar título, modo (player normal/Theater) e se pausou/trocou de faixa.
- O log nativo do fork fica em `%APPDATA%\\com.myagosec.limusic\\limusic-native.log` (em geral `C:\\Users\\<usuário>\\AppData\\Roaming\\com.myagosec.limusic\\limusic-native.log`). O app mantém o log da execução atual; `limusic-native.log.1` é o anterior.
- Procurar/fornecer as linhas com `Best Part lookup`, `Best Part querying public replay graph`, `Best Part replay graph found`, `Best Part publishing target to the native UI`, `Native UI received Best Part event` e `Native UI processed Best Part event`.
- Enviar somente o trecho de log ao redor dessas mensagens e ocultar qualquer informação de conta/identificador pessoal que não seja necessária. Não enviar banco de dados, credenciais ou a pasta AppData inteira.
- Interpretação: sem `lookup starting` = gatilho/guarda; lookup sem gráfico = identidade/contraparte/API/duração; publicação sem evento recebido = ponte de eventos; evento recebido com `applied=false` = identidade do vídeo/modelo; `applied=true` e sem botão = renderização/posicionamento/visibilidade do componente.

### Limites — não confundir aprovação da CI com validação física
- **A pílula visível, seu clique e o seek ainda precisam de confirmação no Windows interativo do responsável.** CI testa backend, modelos, compilação e o instalador, não captura pixels da interface nem realiza o clique manual do usuário.
- A smoke ao vivo usa dois IDs públicos fixos; os segundos exatos só correspondem quando o aplicativo reproduz o mesmo upload/corte. A correção da contraparte pretende cobrir diferenças Song/Video, mas não garante gráfico disponível para todo upload.
- Spotify Canvas / Animated Artwork continua **não implementado** e não está incluído neste Setup. Não anunciar como parte da entrega.
- PR #1 permanece Draft, aberto, base `dev`; não fazer merge sem aprovação explícita.
