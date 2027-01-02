# PROJECT_DIRECTION: fork do LiMusic

Direção mestre do desenvolvimento. Evidências, comparações e trechos de código estão em `LIMUSIC_ANALISE_TECNICA_1.pdf`.

- **Base:** `SimoHypers/limusic` @ `24be2c27201af53db449f5ab83a5c3ff44528b68` (2.0.1, 2026-12-28)
- **Referências:** BitChord @ `4c355f16`, LastWave Desktop @ `2224aa0a` (3.3.1), LastWave Native @ `d20c75dd` (5.5.2)
- **Data:** 2026-12-29
- **Siglas:** `L:` LiMusic, `B:` BitChord, `W:` LastWave Desktop, `N:` LastWave Native. As linhas valem para esses commits.
- **Rótulos:** *Proposta* = meta ou número definido aqui, ainda não medido. *Validar* = depende de teste prático (lista na seção 13).

---

## 1. Como usar este documento em uma sessão nova

1. Leia as seções 2 a 5 e a etapa em que vai trabalhar.
2. Leia `native/AGENTS.md` e `native/SCREENS.md` do repositório antes de escrever interface. As regras de lá continuam valendo.
3. Trabalhe em **uma** etapa por vez. Não avance com critério de aceitação em aberto.
4. Decisão nova que afete outras telas: registre em `native/DECISIONS.md` com prefixo próprio (`F1`, `F2`…), para não colidir com os `D` do projeto original.
5. Não invente APIs do GPUI. As versões são fixas; procure o método no código em `native/vendor`.

## 2. Visão do produto

Player desktop de YouTube Music, nativo, com acabamento inspirado em Apple Music e Cider: capas que se movem, páginas de artista com presença, superfícies de vidro e tipografia contida. Continua leve e estável como o LiMusic.

**Ordem de prioridade em qualquer conflito:** reprodução de áudio → correção do conteúdo exibido → desempenho → aparência.

### Objetivos visuais

- Vidro convincente, com camadas claras e contraste legível.
- Luz e cor derivadas da arte da faixa ou do artista.
- Capas e fotos em alta resolução.
- Transições curtas e discretas, com os tempos já definidos em `motion.rs`.
- Aparência de aplicativo desktop. Material You continua como opção existente, não como identidade.

### Objetivos funcionais

- Capas animadas de quatro fontes, com fallback.
- Página de artista com vídeo, foto promocional e logo quando confiáveis.
- Botão Best Part.
- Tudo o que o LiMusic já faz, sem regressão.

## 3. Regras de escopo (obrigatórias)

1. O LiMusic é a base. Sem reescrita e sem troca de GPUI, Rust ou libmpv.
2. YouTube Music é a única fonte de busca, metadados e reprodução.
3. BitChord e LastWave são referências. Não portar componentes egui, Svelte ou Compose.
4. Last.fm e ListenBrainz **já existem**: preservar e testar. Não criar integração nova, nem usá-los como fonte de imagem.
5. O envio de Now Playing aos serviços continua. **Não criar tela, painel ou página Now Playing** no estilo do BitChord.
6. Spotify: opcional, desligado por padrão, **somente Canvas**. A importação de playlists que já existe no LiMusic permanece como está e não se amplia.
7. Tidal: provedor **obrigatório do plano**, somente para capa em vídeo. Sem login, reprodução, biblioteca ou playlists.
8. Sem SoundCloud e sem outras plataformas.
9. Artist Hero Video ≠ Animated Artwork. Foto promocional ≠ avatar ≠ capa. Logo ≠ wordmark ≠ assinatura.
10. Nenhum efeito visual justifica instabilidade no áudio.

**Interpretação adotada:** o LiMusic já tem uma visão do player com a capa grande e um modo teatro. A arte animada substitui a imagem **dentro desse espaço existente**, sem mudar o layout. Isso não é uma nova tela Now Playing.

## 4. O que já existe e será preservado

| Área | Onde |
|---|---|
| Decks de áudio, gapless, crossfade, EQ, efeitos | `L: crates/player/src/lib.rs` |
| Fila, orquestração, contas, sessão | `L: crates/core/src/state.rs`, `orchestrator.rs` |
| Scrobbling completo e suas configurações | `L: crates/core/src/lastfm.rs`, `listenbrainz.rs`, `native/src/ui/settings/scrobbling.rs`, `topbar.rs` |
| Clipes musicais, teatro, luz ambiente | `L: crates/player/src/frames.rs`, `native/src/ui/video.rs`, `theater.rs`, `room.rs` |
| Letras, karaokê, editor | `L: crates/core/src/lyrics.rs`, `crates/karaoke` |
| Listen Together, dispositivos, Discord | `L: crates/core/src/listentogether`, `devicelink.rs`, `discord.rs` |
| Importação do Spotify sem conta | `L: crates/core/src/spotify.rs`, `import.rs` |
| Cache de capas com descarte | `L: native/src/ui/covers.rs` |
| Banner do artista, que **já é** foto promocional | `L: native/src/ui/detail.rs:2163` |
| Mini player, bandeja, atalhos, zoom, idiomas, backup | `L: native/src/` |

## 5. Arquitetura

### 5.1. Princípios

- **Engine sem interface.** Rede, correspondência, cache e regras em `crates/core`. A janela pede e desenha.
- **Áudio isolado.** Nada novo segura trava de `Decks`, consulta mpv na thread de eventos ou cria contexto GL na thread principal.
- **Capa estática primeiro.** Toda animação é acréscimo que pode falhar sem ser notada.
- **Um vídeo por vez** no aplicativo inteiro.
- **Na dúvida, não mostrar.** Arte errada é pior que nenhuma.
- **Reutilizar antes de criar:** `http::client()`, `rt`, `Db`, `covers`, `motion`, `room`, `DynamicTexture`.

### 5.2. Módulos novos

```
crates/core/src/artwork/
  mod.rs         ArtworkService: cascata, geração, eventos
  identity.rs    Subject, TrackIdentity, normalização e correspondência
  provider.rs    trait Provider, Outcome { Hit, Miss, Failed }, pausa por provedor
  apple_token.rs token anônimo, compartilhado com artist_media se necessário
  apple.rs       Apple Music Motion Artwork
  tidal.rs       Tidal Video Cover
  community.rs   Community Canvas
  spotify.rs     Spotify Canvas (opcional)
  hls.rs         escolha de variante e montagem do fMP4
  clips.rs       arquivos de clipe: download, limite, uso recente
  store.rs       tabela artwork_clip
crates/core/src/artist_media/
  mod.rs  identity.rs  hero.rs  promo.rs  mark.rs  store.rs
crates/core/src/moments.rs              Best Part: cache e validação
crates/innertube/src/models/heatmap.rs  parser e cálculo puro
crates/player/src/loops.rs              LoopPlayer
native/src/ui/clip.rs                   visão de vídeo decorativo
native/src/ui/hero_backdrop.rs          foto e vídeo sob a página do artista
native/src/ui/best_part.rs              botão
native/src/ui/glass.rs                  materiais
```

### 5.3. Contratos

```rust
pub struct TrackIdentity {
    pub video_id: String, pub title: String, pub artists: String,
    pub album: Option<String>, pub album_id: Option<String>, pub duration: Option<f64>,
}
pub enum Subject { Album(String), Track(String) }   // "alb:MPRE…" | "vid:…"

pub enum Outcome { Hit(Clip), Miss, Failed(Failure) }
pub enum Failure { Network, Server, RateLimited(Option<Duration>), Denied, Changed }

pub struct Clip {
    pub provider: ProviderId, pub source: ClipSource,   // Mp4(url) | Hls(master)
    pub shape: Shape,                                   // Square | Tall | Wide
    pub scope: Scope,                                   // Album | Track
    pub title: Option<String>, pub artist: String, pub album: Option<String>,
}
```

`Failure` nunca vai para o banco. É a correção mais importante em relação a LastWave e BitChord, que gravam queda de rede como "não existe".

### 5.4. Fluxo da capa animada

1. `now-playing` chega. A capa estática aparece como hoje.
2. O serviço incrementa a **geração** e espera 400 ms. Trocas rápidas não geram rede.
3. Consulta memória e SQLite, por álbum e por faixa.
4. Sem resposta válida, percorre os provedores na ordem do usuário, com no máximo 8 s cada e 20 s no total.
5. `clips.rs` garante o arquivo local.
6. Evento `artwork-clip { videoId, path, shape, provider }`. A janela descarta se a geração ou o `videoId` já mudou.
7. `ClipView` toca. O primeiro quadro entra em fade de 360 ms sobre a capa.

Cancelar a espera de uma faixa não cancela um download quase completo, mas ele perde prioridade. Remover sempre a chave "em andamento" por um guard com `Drop`.

### 5.5. LoopPlayer

`VideoFrames` depende de `Arc<Decks>` (`L: crates/player/src/frames.rs:60`) e só pode ser registrado uma vez por player. **Não reutilizar o objeto dos clipes musicais.**

- Extrair de `frames.rs` uma origem mínima: quais instâncias existem, qual está ativa e como mostrar ou ocultar. `Decks` e `LoopPlayer` a implementam.
- `LoopPlayer` tem instância própria: sem áudio (`aid=no`, `ao=null`), `loop-file=inf`, `vo=libmpv`, `panscan=1.0`, somente arquivo local.
- Parâmetros de aceleração definidos pela medição V1.
- Destruído 5 s após sair da tela.
- `panscan` preenche a área: Canvas vertical é cortado ao centro no quadro quadrado.

### 5.6. Quem pode tocar vídeo

| Prioridade | Situação | O que toca |
|---|---|---|
| 1 | Clipe musical ligado e visível | Caminho atual, sem mudança |
| 2 | Player ou teatro visível | Capa animada |
| 3 | Página de artista visível | Hero Video |
| 4 | Página de álbum visível | Capa animada do álbum |
| – | Outro caso | Nada |

Um único `ClipArbiter` na `Shell` decide. Mini player usa capa estática na primeira versão.

**Pausar o vídeo quando:** música pausada (capa), janela minimizada ou oculta, visão fora da área visível, Reduce Motion, modo de desempenho, economia opcional sem foco.

## 6. Fontes de mídia

### 6.1. Prioridade

**Automática:** Apple → Tidal → Community → Spotify (se habilitado e conectado).

O usuário pode escolher uma fonte preferida, que passa à frente; as demais mantêm a ordem. O primeiro resultado **válido** vence: não há busca paralela para comparar qualidade. Como o banco guarda uma linha por provedor, mudar a preferência não apaga nem repete buscas.

### 6.2. Correspondência

- Normalizar: NFD sem acentos, minúsculas, letras e números de qualquer alfabeto, espaços únicos.
- **Artista:** o principal da faixa precisa estar entre os créditos do resultado, comparado por nome inteiro.
- **Título:** igual após remover participação e origem de trilha. "Live", "Remix", "Acoustic" e "Sped up" são gravações diferentes.
- **Álbum:** igual após remover palavras de edição, conforme `clean_album` do BitChord (`B: src/canvas.rs:76`). "Taylor's Version" permanece.
- **Single:** aceita o clipe do álbum só quando a gravação é a mesma (`own_album`).
- **Duração:** quando os dois lados informam, diferença de no máximo 5 s ou 5%, o que for maior.
- **Sem álbum conhecido:** aceitar apenas resultado de faixa com título, artista e duração confirmados.
- Compilações descartadas.
- Mudou a regra: aumentar `matcher`, e as linhas antigas deixam de valer.

### 6.3. Apple Music Motion Artwork

Token anônimo do web player; busca com `extend=editorialVideo&include=albums`; se faltar, consulta o álbum. Preferir quadrado, depois bruto, depois vertical. Baixar o fMP4 inteiro, escolhendo a menor variante H.264 que cubra o tamanho desenhado. Loja `us`, com a região do usuário como segunda tentativa. **Não usar** o servidor de terceiros do LastWave (`artwork.m8tec.top`).

Referências: `B: src/canvas.rs:196`, `W: src-tauri/src/integrations/artwork/apple_music_canvas.rs:454`.

### 6.4. Tidal Video Cover

**Tarefa concreta da Etapa 2.** Referência: `W: src-tauri/src/integrations/artwork/tidal_canvas.rs:24`.

1. `GET api.tidal.com/v1/search` com `X-Tidal-Token`, `types=TRACKS`, `limit=10`, `countryCode`.
2. Validar título, artista, álbum e **duração** (o LastWave não a compara).
3. Ler `album.videoCover`; sem ele, buscar `types=ALBUMS`.
4. Validar o UUID: cinco grupos hexadecimais. Trocar `-` por `/` e montar `resources.tidal.com/videos/…/1280x1280.mp4`.
5. Salvar com escopo de álbum.

- **País:** região da sessão do YouTube Music, depois `US`. Não usar `LANG`, ausente no Windows.
- **Token e modelo de URL** em constantes de um só arquivo.
- **Falhas:** 401/403 pausa por 24 h; 429 respeita `Retry-After`; rede não grava nada.
- **Se o endpoint deixar de funcionar:** registrar no diagnóstico, manter os clipes em cache, avaliar a API oficial de desenvolvedores do Tidal. Não remover o provedor em silêncio.

### 6.5. Community Canvas

Manifesto JSON único (`items[]` com `song`, `artist`, `album`, `url`), 187 itens em 2026-12-29. Cache em disco por 24 h, versão anterior mantida em caso de falha, até 2 MB, só HTTPS. Entrada sem álbum é aceita se título e artista baterem e o álbum da faixa não for conhecido.

### 6.6. Spotify Canvas

- Último provedor a ser implementado, desligado por padrão.
- **Exige conta.** Sem conexão, os outros três funcionam normalmente.
- Login por WebView no processo `crates/login`, em modo próprio. Colar o cookie só como alternativa avançada.
- `sp_dc` no cofre do sistema. **Nunca** em texto no SQLite, no log ou no backup. Exige nova dependência (`keyring`) e, para o TOTP, `hmac` e `sha1`; justificar na etapa.
- Consulta `canvas` do `pathfinder`, com renovação de hash como já faz `L: crates/core/src/spotify.rs:302`.
- Aviso antes do login: método não oficial, com possível risco para a conta.

### 6.7. Artista

**Identidade, sempre antes de tudo.** O `channel_id` do YouTube Music é a chave local.

1. iTunes Search por nome exato normalizado.
2. **Sempre** confirmar com músicas do artista, mesmo com um só candidato. O LastWave pula isso (`W: src-tauri/src/integrations/artwork/apple_music_artist.rs:76`) e pode aceitar um homônimo.
3. Aceitar com 2 músicas confirmadas, ou 1 quando houver candidato único. Empate: não exibir.
4. Guardar o ID por 180 dias.

**Hierarquia de exibição:**

| Nível | Fonte | Critério |
|---|---|---|
| 1. Hero Video | Página do artista no Apple Music, `motionArtistWide16x9`, depois `motionArtistFullscreen16x9` | ID igual, HTTPS, `mvod.itunes.apple.com` |
| 2a. Foto promocional | Banner do YouTube Music, já usado hoje | Proporção ≥ 1,5 e largura ≥ 1200 px |
| 2b. Foto promocional | `og:image` da mesma página do Apple Music | ID confirmado; tamanho a validar |
| 3. Avatar | YouTube Music | Retrato, nunca esticado como banner |

Nunca usar capa de álbum, Canvas, vídeo de álbum ou Deezer por nome.

**Logo e wordmark:** canal → MusicBrainz → MBID → fanart.tv (`hdmusiclogo`, `musiclogo`). Requisitos: MBID confirmado, transparência, proporção de 1,2 a 8, contraste. Assinaturas manuscritas não entram como logo. O nome em texto é o padrão e continua como rótulo acessível.

## 7. Best Part

- **Fonte:** gráfico "Mais repetidos" do YouTube. Na interface e na documentação, nunca chamar de reconhecimento de refrão.
- **Consulta:** `next` com cliente `WEB`, anônima, após 5 s da mesma faixa. O `next` atual do YouTube Music não traz o dado.
- **Cálculo:** o do BitChord (`B: src/heatmap.rs:134`). O do LastWave cria picos falsos em músicas sem destaque.
- **Alvo:** centro do segmento de amostra com maior residual, menos 0,8 s de antecipação para a prévia, conforme a referência BitChord. Não usar o início bruto do marcador.
- **Válido se:** há destaque, a duração confere em `max(5 s, 5%)`, alvo ≥ 20 s e a mais de 10 s do fim; não é podcast nem ao vivo.
- **Visível:** nos 12 primeiros segundos após ficar pronto, e ao passar o ponteiro na barra, enquanto a posição estiver a mais de 3 s do alvo. Some após o uso.
- **Seek:** `AppState::user_seek`. Oculto para convidado sem controle no Listen Together.
- **Cache:** com pico, 30 dias; sem pico, 7 dias; erro não é gravado.

### Alinhamento obrigatório

O botão é ancorado **no próprio Play/Pause** (`L: native/src/ui/bar.rs:1026`), não na fileira, no cartão ou na janela.

```rust
const W: f32 = 200.;                       // caixa fixa, par
div().relative().flex_none().size(px(PLAY))
    .child(toggle)
    .child(div().absolute()
        .left(px((PLAY - W) / 2.))         // centro da caixa = centro do botão
        .bottom(px(PLAY + 14.))            // 6 px até a borda do cartão + 8 px
        .w(px(W)).h(px(28.))
        .flex().justify_center()
        .child(AnyView::from(best_part).cached(/* W × 28 */)))
```

- A pílula é um `div` sólido com `occlude`; a caixa em volta não captura cliques.
- Por ser absoluta, não move outros controles.
- Cede lugar quando a barra de seleção da página está visível. Avisos do app ficam acima dela.
- Mesma solução no dock do modo teatro. Não aparece no mini player.

## 8. Identidade visual

**Vidro em três níveis:**

1. **Vidro de arte (padrão):** o painel recorta, na sua posição, a arte já desfocada de `room.rs`, com tinta, realce de 1 px e sombra.
2. **Vidro de janela (opcional):** `WindowBackgroundAppearance`, com Mica no Windows 11 ou desfoque do compositor.
3. **Desfoque real por elemento (experimental):** Dual-Kawase em wgpu, DirectX e Metal. O GPUI atual **não** tem esse recurso. Só com aprovação explícita após os níveis 1 e 2.

**Regras**

- Contraste mínimo de 4,5:1 para texto e 3:1 para ícones, medido na pior arte. Se não atingir, aumentar a opacidade da tinta.
- Um material por superfície; sem vidro sobre vidro.
- Cores do tema mudam em um passo (D75). Só fundos fazem fade.
- Menus, diálogos e campos de texto mais opacos que os painéis.
- A barra deixa de ser opaca **por decisão do fork**, que substitui parte de D47 e D72. Registrar como `F`.
- Clique em botão nunca depende de uma animação terminar.

## 9. Desempenho e cache

### 9.1. Orçamento (*Proposta*, confirmar em V1)

| Item | Limite |
|---|---|
| Animações desligadas | Sem diferença mensurável em relação à base |
| Capa animada de 720 px, total do processo | até +80 MB de RAM e +10% de um núcleo, na máquina de referência |
| Memória após fechar o vídeo | Volta a até 20 MB da base em 60 s |
| Tempo de quadro com hover e rolagem | Meta existente do projeto: 4 a 5 ms |
| Decodificadores decorativos | 1 |
| Pedidos simultâneos de artwork | 2 |

Se a capa animada não couber: reduzir para 480 px, depois 15 qps, depois avaliar o decodificador do BitChord. Nunca relaxar o orçamento em silêncio.

### 9.2. Caches

| Cache | Limite | Validade |
|---|---|---|
| Resoluções em memória | 128 (LRU) | Sessão |
| `artwork_clip` | 5000 linhas | `hit` 30 dias; `miss` 3 dias; Community 24 h |
| `artist_media` | 2000 linhas | Identidade 180 dias; mídia 30; ausência 7 |
| `song_moment` | 5000 linhas | 30 dias; sem pico 7 |
| Clipes em disco (`clip-cache/`, separada de `audio-cache`) | 256 MB, ajustável; 24 MB por arquivo | Menos usado recentemente |
| Imagens | `covers.rs`, sem cache paralelo | Regras atuais |

Escrever em `.part` e renomear. Validar tamanho e tipo. "Limpar caches" passa a incluir os novos. Os caches não entram no backup.

### 9.3. Modo de desempenho

Desliga vídeo decorativo, vidro e luz em movimento. Reduce Motion do sistema desliga vídeo e movimento, mas mantém o material. O usuário pode desligar cada item separadamente.

### 9.4. Configurações novas

| Chave | Padrão |
|---|---|
| `motion_art` | ligado |
| `motion_art_prefer` | `auto` |
| `motion_art_apple`, `motion_art_tidal`, `motion_art_community` | ligado |
| `motion_art_spotify` | **desligado** |
| `artist_hero_video`, `artist_logo`, `best_part` | ligado |
| `glass` | `art` (`off`, `art`, `window`) |
| `performance_mode` | desligado |
| `clip_cache_mb` | 256 |

Cada chave precisa de: texto em `locales/en.json`, tradução em `pt_BR.json`, entrada na busca das configurações e na lista de preferências do backup (`L: crates/core/src/backup.rs:288`). A tela informa quais serviços recebem título e artista.

## 10. Plano de implementação

**Ordem de execução recomendada:** 0 → 1 → 6 → 2 → 4 → 3 → 5 → 7 → 8. A numeração segue o briefing.

| Etapa | Depende de |
|---|---|
| 0. Identidade do fork | – |
| 1. Fundação | 0 |
| 2. Animated Artwork | 1 |
| 3. Artist Hero Video | 1 e a parte visual da 4 |
| 4. Foto promocional | 1 (a segunda fonte usa a identidade criada na 3) |
| 5. Logo e wordmark | 3 e 4 |
| 6. Best Part | 1 |
| 7. Polimento visual | 2 a 6 |
| 8. Otimização e testes finais | Todas |

**Mudanças em relação à ordem do briefing**

- **Etapa 0 é nova.** Sem ela, o fork pode se atualizar para o LiMusic original.
- **A Etapa 4 pode vir antes da 3.** A foto é a base sobre a qual o vídeo aparece, e já existe em parte.
- **A Etapa 6 é independente** e pode ser feita logo após a 1: baixo risco e valor imediato.
- **Medições não ficam para o fim.** Cada etapa mede; a 8 consolida.

---

### Etapa 0: Identidade do fork

**Objetivo.** O fork compila, instala e se atualiza como produto próprio.

**Arquivos.** `native/src/update.rs`, `native/src/main.rs`, `native/packaging/`, `.github/workflows/`, `crates/core/src/discord.rs`, `listenbrainz.rs`, `lastfm.rs` (só origem das chaves), `README.md`, `THIRD-PARTY-NOTICES.md`.

**Tarefas**

- [ ] Nome, identificador, pasta de dados e trava de instância próprios.
- [ ] Importação opcional e não destrutiva do perfil do LiMusic.
- [ ] Atualizador desligado até haver manifesto e chave de assinatura do fork. Origem atual: `L: native/src/update.rs:21`.
- [ ] Credenciais próprias do Last.fm e do Discord, fora do repositório.
- [ ] Remoto `upstream` e rotina de sincronização.
- [ ] Baseline: CPU, RAM, GPU e tempo de quadro do commit base, no Windows primeiro.

**Dependências.** Nenhuma.

**Riscos.** Perfil compartilhado corromper dados; chave vazada.

**Concluída quando**

- Fork e LiMusic abrem juntos com dados separados.
- Nenhuma verificação de atualização vai ao repositório original.
- Last.fm conecta com credenciais do fork.
- Testes originais passam e a baseline está registrada.

**Testes.** `cargo test --all` na raiz; `cargo test` em `native/`; instalação limpa; as duas versões abertas.

---

### Etapa 1: Fundação

**Objetivo.** Infraestrutura comum, sem mudança visível.

**Arquivos.** Novos: `artwork/{mod,identity,provider,clips,store}.rs`, `player/src/loops.rs`, `native/src/ui/clip.rs`. Alterados: `player/src/frames.rs`, `core/src/db.rs`, `core/src/state.rs`, `core/src/boot.rs`, `native/src/ui/mod.rs`.

**Tarefas**

- [x] Testes da sequência do `Scrobbler` **antes** de tocar no player.
- [ ] Generalizar a origem dos quadros sem mudar o clipe musical. (Implementado e validado por CI; ainda falta regressão manual de vídeo musical, crossfade e teatro no Windows.)
- [ ] `LoopPlayer` tocando arquivo local, em exemplo isolado. (API e exemplo compilados; smoke de inicialização MPV aprovado na CI do Windows; MP4 real ainda não executado.)
- [ ] **V1 e V2:** medir as quatro combinações e escolher.
- [ ] `ClipView` e `ClipArbiter`.
- [ ] Modelos, correspondência, `Outcome`, pausa por provedor, tabelas, arquivos.
- [ ] Configurações base e modo de desempenho.

**Dependências.** Etapa 0.

**Riscos.** Regressão em clipes musicais; custo de memória; caminho de vídeo ainda não exercitado no Windows e no macOS pelo projeto original.

**Concluída quando**

- Clipe musical, crossfade e teatro se comportam como na baseline.
- Um MP4 local roda 60 min sem crescimento de memória acima de 10 MB.
- 100 trocas de clipe não deixam thread, textura ou contexto.
- O orçamento da seção 9.1 foi confirmado ou revisto por escrito.
- Desligar tudo volta aos números da baseline.

**Testes.** Unidade para correspondência, LRU e estados; integração com servidor local para rede, 429, 5xx e arquivo truncado; medição manual.

---

### Etapa 2: Animated Artwork

**Objetivo.** Capas animadas no player, no teatro e no álbum.

**Arquivos.** Novos: `artwork/{apple_token,apple,hls,tidal,community,spotify}.rs`. Alterados: `native/src/ui/{now,theater,detail,mod}.rs`, `settings/appearance.rs`, `locales/`, `crates/login` (só Spotify).

**Subetapas**

| # | Entrega | Critério próprio |
|---|---|---|
| 2.1 | **Apple** | Variante H.264 correta; single e álbum conforme regra; token renovado uma vez |
| 2.2 | **Tidal** | UUID validado; duração e álbum conferidos; país correto no Windows; pausa em 401/403; nenhum login |
| 2.3 | **Community** | Um pedido por 24 h; funciona com manifesto antigo se a rede cair |
| 2.4 | **Cascata, preferência e telas** | Mudar a ordem não refaz buscas válidas |
| 2.5 | **Spotify** (opcional) | Desligado por padrão; cookie só no cofre; sair apaga tudo |

2.1 a 2.4 podem ser lançadas sem a 2.5.

**Dependências.** Etapa 1; V4, V5 e V10 conforme o provedor.

**Riscos.** Endpoints mudarem; arte errada; consumo prolongado.

**Concluída quando**

- A capa estática aparece no mesmo tempo da baseline, com ou sem rede.
- A falha de **cada** provedor, isolada e em conjunto, termina na capa estática, sem aviso de erro.
- Numa amostra fixa de 50 faixas, com homônimos, ao vivo, remix, deluxe e single, há **zero** arte errada.
- Pular 20 faixas em 10 s gera no máximo 1 busca efetiva.
- A mesma faixa ou álbum não repete rede dentro da validade.
- Modo avião não grava `miss`.
- Vídeo para em até 1 s ao pausar, minimizar ou sair da tela.

**Testes.** Respostas gravadas por provedor; clipe corrompido; disco cheio; Reduce Motion; alternância com clipe musical.

---

### Etapa 3: Artist Hero Video

**Objetivo.** Vídeo horizontal na página do artista.

**Arquivos.** Novos: `artist_media/{mod,identity,hero,store}.rs`, `native/src/ui/hero_backdrop.rs`. Alterados: `native/src/ui/detail.rs`, `mod.rs`.

**Tarefas**

- [ ] Identidade com confirmação obrigatória por músicas.
- [ ] Localizar `wideVideoArtwork` por chave, validando o ID, sem índice fixo.
- [ ] Mover a foto do cabeçalho para `HeroBackdrop`, sob a página, no modelo de `L: native/src/ui/sky.rs:54`.
- [ ] Fade entre foto e vídeo; botão discreto para fixar a imagem.
- [ ] **V3:** provar que a página continua em cache.

**Dependências.** Etapa 1; parte visual da Etapa 4.

**Riscos.** Homônimos; página redesenhada a cada quadro; legibilidade.

**Concluída quando**

- A foto aparece como hoje e o vídeo entra depois.
- 20 artistas com nomes repetidos: nenhum vídeo errado.
- Rolagem no tempo de quadro da baseline.
- Sair da página interrompe o vídeo e cancela a busca.
- Não usa tabela, estado nem critério do Animated Artwork.

**Testes.** HTML gravado: normal, sem vídeo, ID diferente, estrutura alterada; navegação rápida entre 10 artistas; janela de 640×620.

---

### Etapa 4: Artist Promotional Image

**Objetivo.** Foto promocional em alta resolução, com fallback correto.

**Arquivos.** Novo: `artist_media/promo.rs`. Alterados: `crates/innertube/src/models/browse.rs` (dimensões das miniaturas), `native/src/ui/{detail,widgets}.rs`.

**Tarefas**

- [ ] Ler largura e altura de todas as miniaturas.
- [ ] Pedir o banner no tamanho da tela, mantendo a proporção.
- [ ] Classificar como promocional ou avatar.
- [ ] Imagem do Apple Music como segunda fonte.
- [ ] Layout de retrato para quem só tem avatar.

**Dependências.** Etapa 1; a segunda fonte depende da identidade da Etapa 3.

**Riscos.** Tamanhos maiores recusados pelo CDN; mais memória por imagem.

**Concluída quando**

- Em tela de 2560 px, a imagem não é ampliada além de 1,25× quando a fonte tem resolução.
- Avatar nunca é esticado como banner; capa de álbum nunca aparece no lugar.
- Tamanho recusado volta ao original sem espaço vazio.

**Testes.** Canais com banner, só avatar, sem imagem; telas a 100%, 150% e 200%.

---

### Etapa 5: Logo e wordmark

**Objetivo.** Marca do artista quando houver certeza.

**Arquivos.** Novo: `artist_media/mark.rs`. Alterados: `detail.rs`, configurações, avisos de terceiros.

**Tarefas**

- [ ] **V8** antes de programar: cobertura em 50 artistas, termos e chave. Se menos de 30% tiverem logo correto, rever o custo da etapa com o responsável.
- [ ] Canal → MBID → fanart.tv; no máximo 1 pedido por segundo ao MusicBrainz.
- [ ] Filtros de proporção, transparência e contraste.
- [ ] Altura máxima e área reservada, para não deslocar o cabeçalho.

**Dependências.** Etapa 3 (identidade) e Etapa 4 (fundo).

**Riscos.** Cobertura baixa; logo antigo ou de fã; exigência de atribuição.

**Concluída quando**

- Sem MBID confirmado, sempre texto.
- Troca de texto por logo sem deslocar botões.
- Leitor de tela continua lendo o nome.
- Nenhuma assinatura exibida como logo.

**Testes.** Homônimos, logo escuro em fundo escuro, muito largo, muito alto, serviço fora do ar.

---

### Etapa 6: Best Part

**Objetivo.** Salto ao trecho mais repetido, alinhado ao Play/Pause.

**Arquivos.** Novos: `innertube/src/models/heatmap.rs`, `core/src/moments.rs`, `native/src/ui/best_part.rs`. Alterados: `innertube/src/endpoints.rs`, `core/src/state.rs`, `native/src/ui/{bar,theater}.rs`.

**Dependências.** Etapa 1 para configurações e tabelas; não depende de vídeo.

**Riscos.** Poucas faixas com dados; mudança na resposta do YouTube; limite de pedidos.

**Concluída quando**

- `|centro x da pílula − centro x do Play/Pause| ≤ 0,5 px` físico em janelas de 640, 900, 1280, 1920 e 2560 px, escalas de 100, 125, 150 e 200%, zoom de 80 a 150%, com e sem painel lateral, música e podcast→música, inglês e português.
- Aparecer ou sumir não muda a posição de nenhum outro controle.
- Seek a no máximo 0,25 s do alvo calculado, sem parar a reprodução.
- Resultado de faixa anterior nunca é aplicado à atual, inclusive ao alternar Song/Video.
- Sem dado, duração divergente ou erro: nada aparece e nada é avisado.
- Consulta anônima, sem cookie, no máximo 1 por faixa.

**Testes.** As curvas de teste do BitChord (Mr. Brightside perto de 58 s, Strobe perto de 400 s); queda contínua e subida final sem pico; teste de layout comparando os retângulos; velocidade de 0,5× e 2×; dispositivo vinculado.

---

### Etapa 7: Polimento visual

**Objetivo.** Identidade Apple Music/Cider coerente em todo o app.

**Arquivos.** Novo: `native/src/ui/glass.rs`. Alterados: `theme.rs`, `theme.css`, `bar.rs`, `sidebar.rs`, `room.rs`, painéis, `cards.rs`, `main_window` em `ui/mod.rs`.

**Tarefas**

- [ ] Tokens de material: tinta, realce, sombra, raio, por tema claro e escuro.
- [ ] Vidro de arte na barra, na lateral e nos painéis de fila e letras.
- [ ] Cor do artista na página do artista; cor da faixa no player.
- [ ] Revisão de tipografia, espaçamento e estados.
- [ ] Vidro de janela opcional.
- [ ] Protótipo do desfoque real, somente se aprovado.

**Dependências.** Etapas 2 a 6.

**Riscos.** Contraste; divergência do original; quebra de temas existentes.

**Concluída quando**

- Contraste da seção 8 atendido com 20 capas extremas.
- Tempo de quadro dentro da meta.
- Todos os temas atuais e o Material You continuam corretos.
- Nenhuma palavra cortada em português na janela mínima.

**Testes.** Comparação de imagens por tela e tema; sonda de quadros (`LIMUSIC_FRAME_PROBE=1`); sem GPU dedicada.

---

### Etapa 8: Otimização e testes finais

**Objetivo.** Liberar com confiança.

**Tarefas**

- [ ] Comparar com a baseline da Etapa 0 em Windows, Linux e macOS, incluindo uma máquina com GPU integrada.
- [ ] Sessão de 8 h com arte animada.
- [ ] Falha de cada serviço por bloqueio de domínio.
- [ ] Regressão completa da seção 11.

**Dependências.** Todas.

**Concluída quando.** Não há regressão crítica, o orçamento é cumprido e a documentação está atualizada.

## 11. Testes de regressão obrigatórios

**Reprodução (toda etapa que toque em `player` ou `core`)**

- [ ] 50 faixas seguidas com gapless, sem intervalo ou estalo novo.
- [ ] Crossfade ligado, inclusive com clipe musical.
- [ ] Seek para frente, para trás, além do buffer e em sequência rápida.
- [ ] Pular 20 faixas rapidamente.
- [ ] Trocar saída de áudio; suspender e retomar.
- [ ] Rede cai e volta durante a faixa.
- [ ] Ao vivo, podcast, arquivo local, velocidade e tom alterados.

**Scrobbling (todas as etapas)**

- [ ] Now Playing enviado uma vez no início; reenviado quando o álbum chega.
- [ ] Scrobble em 50% ou 4 min, o que vier primeiro, por tempo **ouvido**.
- [ ] Menos de 30 s: nada. Seek além do ponto: não dispara.
- [ ] **Usar Best Part não conta o trecho pulado.**
- [ ] Song/Video não duplica. Repetir uma conta de novo.
- [ ] Fila restaurada não anuncia.
- [ ] Título, artista e álbum: edição, separação, artista principal, regras e ignorar, nessa ordem, iguais à prévia.
- [ ] Last.fm fora do ar não afeta ListenBrainz nem o áudio. Token recusado avisa uma vez.

**Interface**

- [ ] Player novo e clássico, com e sem abas, teatro, mini player.
- [ ] Janela mínima, tela cheia, zoom, Reduce Motion, teclado, caneta e toque.
- [ ] Listen Together e dispositivo vinculado: nenhuma URL de clipe trafega entre pessoas.

**Dados**

- [ ] Atualização a partir de um banco 2.0.1 real; retorno à versão anterior sem perda.
- [ ] Backup não contém `sp_dc`, tokens nem os caches novos.
- [ ] "Limpar caches" remove clipes e resoluções, não preferências.

## 12. Decisões e problemas conhecidos

| ID | Decisão | Motivo |
|---|---|---|
| F1 | Segunda instância de mpv para loops, em vez de OpenH264 | Já está no projeto; decodificador novo seria dependência pesada. Revisável por V1 |
| F2 | Uma linha de cache por provedor | Mudar prioridade sem refazer buscas |
| F3 | Erro separado de ausência | Defeito observado nas duas referências |
| F4 | Clipe sempre em arquivo local | Sem rede a cada volta; mpv não disputa conexão |
| F5 | Cálculo de pico do BitChord | O do LastWave gera picos falsos |
| F6 | Best Part ancorado no botão | Alinhamento garantido pelo layout |
| F7 | Banner do YouTube Music é a foto promocional principal | Identidade garantida e sem pedido extra |
| F8 | Hero sob a página | Mantém a página em cache |
| F9 | Vidro de arte antes do desfoque real | GPUI não tem desfoque por elemento |
| F10 | Serviço `artwork.m8tec.top` e fotos do Deezer por nome não são usados | Terceiro sem garantia; risco de homônimo |

**Problemas conhecidos**

- Scrobble que falha por rede se perde: não há fila offline no LiMusic. Correção opcional, não planejada.
- O comentário inicial de `lastfm.rs` diz que o limite usa posição; o código usa tempo ouvido.
- LiMusic guarda cookies do YouTube no SQLite sem cofre do sistema. Fora do escopo, mas não repetir para o Spotify.
- O projeto original registra que clipes musicais no Windows e no macOS ainda não foram executados por ele.
- Provedores não oficiais podem parar a qualquer momento.

**Licenças.** O LiMusic é GPL-3.0-or-later; o BitChord, GPL-3.0-only. Copiar código do BitChord deixa o trabalho combinado sob GPLv3 apenas. Manter autoria e registrar em `THIRD-PARTY-NOTICES.md`.

**Definições que cabem ao responsável pelo projeto**

1. Nome e identificador do fork.
2. Fontes de arte ligadas por padrão (proposta: sim, exceto Spotify) ou pedido de permissão na primeira abertura.
3. Distribuição pública dos provedores não oficiais, idealmente após opinião jurídica.
4. Máquina de referência para o orçamento de desempenho.

## 13. Validações pendentes

| ID | Validar | Antes de |
|---|---|---|
| V1 | Custo do `LoopPlayer`: GL ou software, com ou sem aceleração | Etapa 2 |
| V2 | Loop sem salto nem quadro preto | Etapa 2 |
| V3 | Página em cache com vídeo por baixo | Etapa 3 |
| V4 | Tidal: `videoCover`, `duration`, regiões, tamanhos menores | 2.2 |
| V5 | Apple: token e `editorialVideo` | 2.1 |
| V6 | Apple: `wideVideoArtwork` | Etapa 3 |
| V7 | Tamanhos maiores de banner | Etapa 4 |
| V8 | MusicBrainz e fanart.tv: cobertura e termos | Etapa 5 |
| V9 | Presença do heatmap em 50 faixas | Etapa 6 |
| V10 | Login do Spotify nos três sistemas | 2.5 |
| V11 | Clipe musical atual no Windows e no macOS | Etapa 1 |

## 14. Fora do escopo

Tela Now Playing no estilo BitChord; cliente do Tidal; biblioteca, busca ou reprodução do Spotify; SoundCloud; imagens do Last.fm; assinaturas manuscritas; reescrita da engine de áudio; migração para outra interface gráfica.
