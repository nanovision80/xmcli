# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/);
o projeto segue [versionamento semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado

- Linha de status na borda de baixo: formato, canais, taxa de amostragem, BPM, speed, order,
  padrão e linha do que está soando. Antes do primeiro som, traços no lugar dos números
  (RF-507, RF-620).
- Ajuda das teclas com `?`: um painel sobre o palco com as teclas em vigor. A música e as outras
  teclas continuam funcionando com ele aberto (RF-710).
- Teclas configuráveis na seção `keys` do `config.json` do usuário, por cima das padrão; `null`
  desliga uma tecla: `{"keys": {"p": "play_pause", "g": null}}`. Configuração sem nenhuma tecla
  para sair é recusada (RF-710).

## [0.3.0] — 2026-12-30

O player ganha linguagem visual própria e os controles que faltavam para mexer na música: seek,
tempo, volume e balanço (etapas 5.4 a 5.6 e 5.12). A fase F1 fecha com o restante da etapa 5.

### Adicionado

- Barra de seek: mostra onde está o que está soando dentro da faixa, e as setas `←`/`→`
  avançam e recuam `ui.seek_step_seconds` (5 s por padrão), tocando ou pausado. O seek
  reconstrói o estado dos canais no destino, como se a música tivesse tocado até ali
  (RF-504, RF-207).
- Display de tempo em dígitos grandes, decorrido ou restante, alternado com `t`; o modo inicial
  vem de `ui.time_display` (RF-505). O anúncio da faixa sem interface passa a mostrar a duração
  no mesmo formato, `mm:ss`.
- Sliders de volume (`↑`/`↓`) e de balanço (`[`/`]`), com efeito imediato. Valem para a lista
  inteira; o volume inicial vem de `audio.volume_percent` (RF-506).
- Linguagem visual do player: luz vira caractere, e o que não está em uso recua. Moldura
  preenchida, com um ponto de luz que a percorre conforme a música, e botões em relevo. Três
  famílias de caracteres — blocos, símbolos e letras —, trocadas com `g`; a inicial vem de
  `ui.glyphs`, e terminal sem UTF-8 abre em símbolos (RF-519).
- Tema `reef`, de fundo quase preto e destaque laranja.

### Mudado

- O título fica dentro da borda de cima, e os controles ganharam as linhas do relógio; o palco
  continua com a mesma altura.
- O tema padrão passa de `classic` a `reef`. Para voltar: `"ui": {"theme": "classic"}`.

### Corrigido

- Depois de um estouro do dispositivo, o fim da música era cortado: o relógio contava como
  tocado o silêncio que o estouro inseriu, e a reprodução se dava por terminada antes do
  último quadro soar. Agora ele conta só os quadros de música (RF-406).

## [0.2.0] — 2026-09-24

Primeira versão com interface. Fecha as etapas 3 e 4 do roteiro — o barramento de
visualização, com o erro de sincronismo medido antes de existir a primeira tela, e a camada de
terminal — e abre a etapa 5 com o layout estilo Winamp, o marquee do título e o transporte
(5.1 a 5.3). A fase F1 fecha com o restante da etapa 5.

### Adicionado

- Filas SPSC sem lock e sem alocação depois da partida, com o quadro em que cada mensagem
  ocorre carimbado nela. Fila cheia descarta a mensagem nova e conta a perda, para a interface
  se ressincronizar (etapa 3.1).
- Barramento master pós-mix em blocos fixos de 256 quadros, com o histórico configurável em
  `bus.master_history_ms` (RF-309).
- Snapshot de estado por bloco de render: order, padrão, linha, speed, BPM e nível por canal,
  com a profundidade da fila em `bus.snapshot_capacity` (RF-521).
- Compensação de latência do dispositivo: o relógio publica o instante em que o quadro 0 soou
  e a posição audível interpola entre uma entrega e a seguinte (RF-620). Contra um
  dispositivo simulado, o erro é de 0,04 ms com a máquina quieta e 0,08 ms com metade dos
  processadores ocupados, contra 20 ms sem compensação e um orçamento de 16 ms.
- Início da camada de terminal: modo raw, tela alternativa e cursor oculto (RF-515), e o
  terminal restaurado na saída normal, em pânico — inclusive com `panic = "abort"` — e em
  `SIGINT`, `SIGTERM` e `SIGHUP` (RF-516, RNF-10). Ainda sem uso pelo player, que segue sem
  interface.
- Detecção da profundidade de cor do terminal — sem cor, 16, 256 ou truecolor — por `TERM`,
  `COLORTERM` e, no Windows Terminal, `WT_SESSION`, com `--mono` e `NO_COLOR` desligando a
  cor (RF-514). Por enquanto só aparece no log com `-v`.
- Grade de células e pintura de quadros: só as células que mudaram vão para o terminal, a
  sequência de cor só sai quando muda — inclusive de um quadro para o outro — e o quadro
  inteiro vai num `write` só (RF-515, RF-604, RF-621). A comparação é feita depois de converter
  a cor para o terminal, e caracteres de controle vindos de módulo não chegam a ele.
- Ritmo de quadros adaptativo: o throughput do terminal é medido pelo tempo do `write`, e o
  intervalo entre quadros respeita o menor entre ele e o teto de 400 KB/s, de 30 a 60 fps
  (RF-601, RF-622, RNF-07). Quadro acima do orçamento desce a cor de truecolor para 256 e
  para 16; quadros dentro dele a devolvem (RF-621). Nova seção `ui` na configuração e nova
  opção `--max-frame-bytes`.
- Detecção de mudança de tamanho do terminal, pelo `SIGWINCH` no Unix e pelos eventos do
  console no Windows: a rajada de avisos de um arrasto de janela vira uma resposta só, com o
  tamanho real, e a tela seguinte é repintada inteira (RF-513).
- Primeira interface: com a saída num terminal, o player abre em tela alternativa com a
  moldura do layout estilo Winamp — cabeçalho, palco com toda a altura livre, transporte,
  seek e status — e sai com `q` ou `ctrl+c` (RF-501, RF-513). Abaixo de 80×24 mostra o
  tamanho mínimo. Fora de um terminal, toca como antes.
- Marquee no cabeçalho: título do módulo e nome do arquivo rolando no ritmo clássico —
  parado no começo, corre até o fim, parado no fim, volta —, pelo relógio de parede, não
  pelo da música. Velocidade e pausa em `ui.marquee` (RF-502).
- Transporte: tocar, pausar, parar, faixa anterior e próxima, nas teclas do Winamp (`z`, `x`,
  `c`, `v`, `b`) e em `space`, com o botão do estado atual destacado por cor e por parênteses,
  que valem também sem cor (RF-503). A pausa retoma da amostra exata em que parou; parar
  volta ao começo da faixa.
- A tela fica aberta de uma faixa para a outra; erros de arquivo e o aviso de estouro do
  dispositivo aparecem quando ela fecha, com o estouro somado na lista inteira.
- `config/keymap.json` (teclas → ações) e `config/palettes.json` (temas de cor), validados
  na compilação como o `defaults.json`; o tema vem de `ui.theme`.
- Oito módulos de amostra de licença pública nos quatro formatos, em `samples/`.

### Corrigido

- O fim da música não conta mais como estouro do dispositivo. Tocar um módulo até o fim
  terminava com o aviso errado de elevar `audio.latency_ms` (RF-402).

### Notas

- A interface ganhou um harness de snapshot: a saída passa por um emulador de terminal
  independente (`vt100`) e a tela é comparada com referências em `tests/snapshots/`. Um
  quadro cheio de 80×24 no estilo do cromo custa 5,9 KB; com cor diferente em cada célula,
  de 20 KB (16 cores) a 70 KB (truecolor), acima dos 13,6 KB do orçamento padrão — o palco
  vai precisar da degradação da etapa 6.9.
- Tick, nota e instrumento por canal ainda não entram no snapshot: o libopenmpt não os expõe.
  Chegam com o motor próprio da etapa 8.
- O sincronismo foi medido contra um dispositivo simulado. A medição contra hardware real
  está prevista para a etapa 11.
- No Windows, só a saída normal e o pânico restauram o terminal: lá não existem os sinais do
  RF-516, e em modo raw o `Ctrl+C` chega como tecla.

## [0.1.0] — 2026-09-16

Primeira versão publicada. Fecha a fase **F0** do roteiro (etapas 0 a 2): o player
reproduz corretamente pelo motor externo, ainda sem interface.

### Adicionado

- Fonte única da verdade em `config/defaults.json`, com as structs `serde` de
  `src/config/settings.rs` como schema e validação em tempo de compilação pelo `build.rs`
  (RF-706).
- Mesclagem de configuração em `Settings` congelada, na precedência CLI > env > usuário >
  padrão (RF-706).
- CLI com `clap`, `--help` completo e códigos de saída estáveis (RF-707); `--info` em texto
  e em JSON (RF-703).
- Leitura de arquivo, de `stdin` e de diretório recursivo, com teto de tamanho
  (RF-105, RF-701).
- Detecção de formato por conteúdo, nunca por extensão (RF-101).
- Contêineres `.zip`, `.gz`, `.xz`, `.bz2` e `PP20`, aninhados até 4 camadas, com teto
  contra bomba de descompressão (RF-104).
- Transcodificação CP437 → UTF-8 preservando a arte ASCII (RF-150).
- Modelo `Song` com metadados e o enum `Dialect` (RF-201).
- Erro descritivo para módulo malformado, com o que se lia, o offset e o tamanho real
  (RF-102).
- Saída por `cpal` com seleção de dispositivo, anel SPSC e contagem de estouro
  (RF-401, RF-402); relógio por quadros efetivamente entregues (RF-406).
- Trait `Engine` com o `libopenmpt` como primeira implementação, mais o backend nulo para
  medição determinística sem dispositivo (RF-405).
- Render offline para WAV de 16 bits (RF-403) e PCM cru `f32` em `stdout` (RF-404).
- Alvos de fuzzing para loaders e contêineres, e varredura determinística de truncamento e
  corrupção que roda no CI sem nightly (RNF-09).
- CI em matriz Linux, macOS e Windows: `fmt`, `clippy -D warnings`, testes, build de release
  e um job que guarda a MSRV 1.85.

### Notas

- O Windows compila com `--no-default-features`: o `openmpt-sys` apenas linka contra a
  libopenmpt do sistema, que não tem pacote pronto no runner. A etapa 8 do roteiro traz o
  motor próprio e remove essa assimetria.
- A reprodução por dispositivo real ainda não foi exercitada em hardware de áudio; o teste de
  resistência de 30 minutos sem xrun está previsto para a etapa 11.
- O descompressor `PP20` foi verificado apenas contra fluxos construídos a partir da descrição
  do formato, ainda não contra um arquivo real.

[Não lançado]: https://github.com/nanovision80/xmcli/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/nanovision80/xmcli/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/nanovision80/xmcli/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/nanovision80/xmcli/releases/tag/v0.1.0
