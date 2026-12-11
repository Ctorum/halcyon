# Halcyon

Jogo top-down em pixel art (Rust + Bevy). Primeira fase: o exterior do templo abandonado no alto da montanha.

## Rodar

```sh
cargo run
```

A primeira compilação demora alguns minutos. Na tela de título, `1` escolhe ela e `2` escolhe ele. A fase começa no pé da montanha, na floresta, e sobe até o templo.

| tecla (padrão) | ação |
|---|---|
| WASD ou setas | andar (8 direções) |
| Espaço ou Shift esquerdo | dash |
| O ou clique esquerdo | golpe de katana; aperte de novo no ritmo para o combo de 6 |
| O logo após o dash | golpe ascendente: lança o inimigo ao ar |
| 1 | imbuir a katana de luz (8 s; recarga 12 s) |
| 2 | pilar de luz no slime mais próximo (recarga 3 s) |
| 3 a 0 | livres, para as próximas habilidades |

Combo: kesa-giri (diagonal), gyaku-kesa (volta), varrida larga, giro, corte de cima e estocada que empurra o inimigo.
Com a katana imbuída, a estocada final e o golpe ascendente chamam 2 espadas de luz de direções aleatórias.

### Trocar as teclas

Na primeira execução o jogo cria `keybinds.txt` ao lado de onde você roda (`cargo run`, na raiz do projeto). Edite uma linha por ação
(`ataque = O`, `dash = Space, ShiftLeft`, `habilidade1 = 1`...), com várias teclas separadas por vírgula. Tecla inválida mantém o padrão
e avisa no terminal. Apague o arquivo para voltar ao padrão. A escolha do personagem no título usa sempre 1 e 2.

A mira é a direção em que o personagem está virado.

## Conferir

```sh
cargo test                        # regras: colisão, caminho até o templo, direções, alcance e dano
HALCYON_DEMO=/tmp/demo cargo run  # joga sozinho, salva capturas na pasta e fecha
HALCYON_HERO=2 HALCYON_DEMO=/tmp/demo cargo run
```

## Código (`src/`)

`keys.rs` teclas configuráveis · `level.rs` mapa, objetos e colisão · `player.rs` movimento, combo e magias · `slime.rs` inimigo e resolução dos golpes ·
`fx.rs` efeitos, números de dano e pausa/tremor · `assets.rs` folhas de sprites · `demo.rs` autoteste.

## Arte (`assets/`)

Os PNGs de tiles, efeitos, slime e ações saem dos scripts em `tools/` (`art_tiles.py`, `art_fx.py`,
`art_actions.py`, `art_font.py`); `tools/to_aseprite.lua` gera os `.aseprite` correspondentes.
**Rodar um script de novo sobrescreve o que foi retocado à mão.** `art_actions.py` lê as camadas que
`tools/export_layers.lua` exporta dos personagens (rode no Aseprite antes).

A fonte vem do projeto `pdrop` (licença MIT); `damage.png` é a mesma fonte com contorno.
