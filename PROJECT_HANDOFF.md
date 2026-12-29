# PROJECT_HANDOFF — LiMusic Fork

> Documento vivo de continuidade. Atualizar neste mesmo arquivo em cada marco relevante do desenvolvimento. A verdade operacional é o código e o histórico Git verificados no momento da sessão; este documento preserva contexto, decisões, evidências, pendências e método de retomada.

**Última atualização:** 2026-12-29  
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

### Código efetivamente inspecionado na ponta de dev

- `native/src/main.rs`: ainda define `APP_NAME = "Limusic"`, `APP_ID = "limusic-native"` e usa o diretório de dados `com.limusic.desktop`. O comentário indica que a aplicação nativa compartilha perfil e instância com o app Tauri original.
- `native/src/update.rs`: na base original apontava para o manifesto e a chave do upstream; na branch atual do fork foi alterado para fail-closed, exigindo `LIMUSIC_FORK_UPDATE_MANIFEST` e `LIMUSIC_FORK_UPDATE_PUBKEY` configurados no build. Não permitir fallback para o upstream.
- `crates/core/src/lastfm.rs`: credenciais são lidas de variáveis de ambiente, arquivo `lastfm.keys` e valores de build; o fork precisa de credenciais próprias. Não incluir segredos no Git.
- `crates/player/src/frames.rs`: `VideoFrames` ainda guarda `Arc<Decks>`; `on_new_deck` instala callback com `OnceLock`. Isso confirma o acoplamento que motiva a abstração/LoopPlayer.
- `crates/core/src/state.rs`: existe `user_seek`, candidato correto para Best Part, mas revalidar assinatura e comportamento na branch atual.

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

- Nome comercial do fork e identificador de app/dados ainda **não foram definidos pelo responsável**. Não inventar silenciosamente.
- Atualizador ainda aponta ao repositório original; deve ficar desativado para o fork até manifesto, URL e chave próprios estarem prontos.
- Credenciais Last.fm/Discord precisam ser próprias; não reutilizar segredo do upstream.
- Máquina/ambiente de baseline precisa ser registrado por execução. Máquina Windows de referência indicada pelo usuário: Ryzen 5 2400G, RTX 2060, 16 GB RAM 2400 MHz, Windows 10. Não recomendar compra de hardware como solução.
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

Perguntar somente quando forem realmente bloqueadoras; não repetir perguntas já respondidas em conversas anteriores se o histórico/Memória disponível trouxer a resposta.

1. Nome comercial do produto e identificador próprio (nome ainda não definido nesta atualização).
2. Se fontes de artwork Apple/Tidal/Community vêm ligadas por padrão (Direction propõe sim; Spotify não).
3. Intenção de distribuição pública e avaliação dos endpoints/termos de terceiros.
4. Confirmar máquina de referência e condições da baseline.

Até o nome/identificador ser escolhido, não renomear de forma arbitrária os instaladores, bundle IDs, diretórios de perfil, single-instance locks ou branding; preparar mudanças reversíveis e isoladas.

---

## 9. Log de continuidade

### 2026-12-29 — Início da continuidade no fork limpo

**Feito**
- Fork `mYagoSec/limusic` confirmado.
- PDF técnico de 33 páginas e `PROJECT_DIRECTION_1.md` lidos; ambos estão preservados em `docs/cloud-analysis/` na branch de trabalho.
- `native/AGENTS.md`, `native/README.md`, `native/PARITY.md`, `native/SCREENS.md` consultados.
- Confirmada diferença entre a base auditada `master` 2.0.1 e a branch `dev` mais nova (68 commits à frente, 139 arquivos divergentes).
- Criada `work/continuity-handoff` a partir da ponta de `dev`.
- Criado `PROJECT_HANDOFF.md` com contexto, regras, matriz de etapas, estado inicial, fontes e prompt global de continuidade.
- `PROJECT_DIRECTION_1.md` copiado integralmente para a branch; nome do PDF corrigido para `LIMUSIC_ANALISE_TECNICA_1.pdf`.
- PDF incluído na branch preservando o blob original do GitHub.
- Código atual inspecionado em `main.rs`, `update.rs`, `lastfm.rs`, `frames.rs` e `state.rs`.
- Primeira correção da Etapa 0 implementada: o atualizador herdado fica desabilitado sem `LIMUSIC_FORK_UPDATE_MANIFEST` e `LIMUSIC_FORK_UPDATE_PUBKEY`; a URL de releases/notas foi direcionada ao fork, e a transição para o app clássico original foi desabilitada.
- `native/src/ui/updates.rs` não inicia verificações silenciosas nem ações de atualização quando o canal próprio não está configurado.
- `native/src/ui/settings/about.rs` esconde os controles de atualização enquanto o canal próprio estiver desabilitado.
- O commit de revisão/formatação desses arquivos é `9bb6fea538ac484e010e580f78516f63433e5d54`.
- PR #1 draft aberto para `dev`; não mesclado. O PR existe para revisão e tentativa de disparar os checks.

**Não feito / não alegar**
- CI, `cargo fmt`, `cargo test`, build ou execução visual ainda não foram confirmados nesta atualização.
- Nenhuma medição de CPU/RAM/GPU feita.
- Endpoints Apple, Tidal, Spotify, MusicBrainz/fanart.tv não foram validados ao vivo nesta sessão.
- Identidade comercial/identificador do fork ainda não definidos.
- Isolamento do diretório de dados, app ID, single-instance lock, credenciais próprias Last.fm/Discord e baseline ainda não implementados.

**Estado técnico confirmado**
- Código do updater no commit de trabalho `9bb6fea538ac484e010e580f78516f63433e5d54`: não contém URLs de update do upstream; `check()` retorna sem rede se o fork não tiver manifesto e chave próprios.
- A UI não agenda verificações silenciosas e não mostra controles de update sem a configuração própria.
- A transição "Back to classic" para o aplicativo original está desligada.
- Perfil e ID de instância ainda compartilham identidade do app original; Etapa 0 continua incompleta.
- Vídeo atual continua acoplado a `Decks`.
- Credenciais Last.fm têm caminho de arquivo/ambiente/build; credenciais próprias do fork não configuradas.

**Validação e limitações desta sessão**
- PR #1 draft aberto para `dev`; nenhum merge foi feito.
- GitHub Actions não publicou execuções: `actions/runs` retornou 0 workflows e o commit ficou com status `pending` sem checks. Portanto, CI ainda não validou o código.
- Não foi possível clonar o repositório neste runtime por indisponibilidade de resolução de `github.com`; não alegar `cargo fmt`, `cargo test`, build ou execução visual.
- Foi feita revisão estática dos arquivos e ajuste manual de formatação, mas isso não substitui rustfmt/compilação.

**Próximo passo dinâmico**
Primeiro descobrir por que Actions não está executando no fork e obter validação real de rustfmt/testes/build. Se Actions estiver desativado por padrão no fork, habilitar pela UI do GitHub ou usar outro ambiente local conectado. Só depois considerar a subetapa do updater aprovada. Em seguida seguir a próxima unidade segura da Etapa 0, sem inventar o nome/ID do produto e sem modificar o perfil até haver uma estratégia de migração/isolamento testável.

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

Se o nome/identificador do aplicativo ainda não estiver registrado como decisão confirmada no handoff ou no histórico do responsável, não invente um. Continue tarefas independentes disso e mantenha branding/IDs isolados até haver decisão.

Comece pela verificação do estado atual do repositório e do código. Só depois decida o que fazer. Não pergunte novamente algo que já esteja respondido no histórico ou no handoff. Seja honesto sobre limitações e não prometa trabalho em segundo plano.
```
