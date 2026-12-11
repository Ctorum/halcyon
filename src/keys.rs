//! Teclas configuráveis: lidas de `keybinds.txt` (uma linha `acao = TECLA, TECLA`), criado com o padrão se faltar.

use bevy::prelude::*;

const FILE: &str = "keybinds.txt";

const DEFAULTS: &str = "\
# Teclas do Halcyon. Várias teclas por ação, separadas por vírgula. Apague o arquivo para voltar ao padrão.
# Nomes: A-Z, 0-9, Space, Enter, Tab, ShiftLeft, ShiftRight, ControlLeft, AltLeft, ArrowUp/Down/Left/Right, F1-F12
cima = W, ArrowUp
baixo = S, ArrowDown
esquerda = A, ArrowLeft
direita = D, ArrowRight
dash = Space, ShiftLeft
ataque = O
# habilidades 1 a 10 (o 10 é a tecla 0). Hoje: 1 imbuir a katana de luz, 2 pilar de luz
habilidade1 = 1
habilidade2 = 2
habilidade3 = 3
habilidade4 = 4
habilidade5 = 5
habilidade6 = 6
habilidade7 = 7
habilidade8 = 8
habilidade9 = 9
habilidade10 = 0
";

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Keys {
    pub up: Vec<KeyCode>,
    pub down: Vec<KeyCode>,
    pub left: Vec<KeyCode>,
    pub right: Vec<KeyCode>,
    pub dash: Vec<KeyCode>,
    pub attack: Vec<KeyCode>,
    pub skills: [Vec<KeyCode>; 10],
}

type Table = Vec<(String, KeyCode)>;

fn table() -> Table {
    use KeyCode::*;
    let letters = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV,
        KeyW, KeyX, KeyY, KeyZ,
    ];
    let digits = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    let fkeys = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    let mut t: Table = Vec::new();
    for (i, k) in letters.into_iter().enumerate() {
        t.push((((b'A' + i as u8) as char).to_string(), k));
    }
    for (i, k) in digits.into_iter().enumerate() {
        t.push((i.to_string(), k));
    }
    for (i, k) in fkeys.into_iter().enumerate() {
        t.push((format!("F{}", i + 1), k));
    }
    for (n, k) in [
        ("Space", Space),
        ("Enter", Enter),
        ("Tab", Tab),
        ("ShiftLeft", ShiftLeft),
        ("ShiftRight", ShiftRight),
        ("ControlLeft", ControlLeft),
        ("ControlRight", ControlRight),
        ("AltLeft", AltLeft),
        ("AltRight", AltRight),
        ("ArrowUp", ArrowUp),
        ("ArrowDown", ArrowDown),
        ("ArrowLeft", ArrowLeft),
        ("ArrowRight", ArrowRight),
    ] {
        t.push((n.to_string(), k));
    }
    t
}

fn parse_list(text: &str, table: &Table) -> Option<Vec<KeyCode>> {
    let keys: Option<Vec<KeyCode>> = text
        .split(',')
        .map(|name| {
            let name = name.trim().trim_start_matches("Key").trim_start_matches("Digit");
            table.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, k)| *k)
        })
        .collect();
    keys.filter(|k| !k.is_empty())
}

impl Keys {
    /// Lê o texto; linha desconhecida ou tecla inválida é ignorada (fica o padrão) e devolvida como aviso.
    pub fn parse(text: &str) -> (Keys, Vec<String>) {
        let table = table();
        let mut keys = Keys::default_keys(&table);
        let mut warnings = Vec::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let Some((action, value)) = line.split_once('=') else {
                warnings.push(format!("linha sem '=': {line}"));
                continue;
            };
            let action = action.trim().to_lowercase();
            let Some(list) = parse_list(value, &table) else {
                warnings.push(format!("tecla desconhecida em: {line}"));
                continue;
            };
            let slot = match action.as_str() {
                "cima" => &mut keys.up,
                "baixo" => &mut keys.down,
                "esquerda" => &mut keys.left,
                "direita" => &mut keys.right,
                "dash" => &mut keys.dash,
                "ataque" => &mut keys.attack,
                other => match other.strip_prefix("habilidade").and_then(|n| n.parse::<usize>().ok()) {
                    Some(n) if (1..=10).contains(&n) => &mut keys.skills[n - 1],
                    _ => {
                        warnings.push(format!("ação desconhecida: {action}"));
                        continue;
                    }
                },
            };
            *slot = list;
        }
        (keys, warnings)
    }

    fn default_keys(table: &Table) -> Keys {
        let mut keys = Keys {
            up: vec![],
            down: vec![],
            left: vec![],
            right: vec![],
            dash: vec![],
            attack: vec![],
            skills: Default::default(),
        };
        // o texto padrão é a única fonte dos padrões
        for line in DEFAULTS.lines().filter(|l| !l.starts_with('#') && l.contains('=')) {
            let (action, value) = line.split_once('=').unwrap();
            let list = parse_list(value, table).expect("padrão válido");
            match action.trim() {
                "cima" => keys.up = list,
                "baixo" => keys.down = list,
                "esquerda" => keys.left = list,
                "direita" => keys.right = list,
                "dash" => keys.dash = list,
                "ataque" => keys.attack = list,
                other => keys.skills[other["habilidade".len()..].parse::<usize>().unwrap() - 1] = list,
            }
        }
        keys
    }

    pub fn load() -> Keys {
        let text = match std::fs::read_to_string(FILE) {
            Ok(text) => text,
            Err(_) => {
                let _ = std::fs::write(FILE, DEFAULTS);
                DEFAULTS.to_string()
            }
        };
        let (keys, warnings) = Keys::parse(&text);
        for w in warnings {
            warn!("{FILE}: {w}");
        }
        keys
    }

    /// Nome curto da primeira tecla, para a barra de comandos.
    pub fn label(list: &[KeyCode]) -> String {
        let table = table();
        list.first()
            .and_then(|k| table.iter().find(|(_, c)| c == k))
            .map_or("?".to_string(), |(n, _)| n.to_uppercase())
    }
}

pub fn pressed(input: &ButtonInput<KeyCode>, list: &[KeyCode]) -> bool {
    input.any_pressed(list.iter().copied())
}

pub fn just_pressed(input: &ButtonInput<KeyCode>, list: &[KeyCode]) -> bool {
    input.any_just_pressed(list.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse_and_a_file_can_rebind_one_action_without_touching_the_rest() {
        let (keys, warnings) = Keys::parse(DEFAULTS);
        assert!(warnings.is_empty());
        assert_eq!(keys.attack, vec![KeyCode::KeyO]);
        assert_eq!(keys.skills[9], vec![KeyCode::Digit0]);
        let (custom, warnings) = Keys::parse("ataque = J, Space\ndash = ??\nlixo = A\n");
        assert_eq!(custom.attack, vec![KeyCode::KeyJ, KeyCode::Space]);
        assert_eq!(custom.dash, keys.dash, "tecla inválida mantém o padrão");
        assert_eq!(warnings.len(), 2);
        assert_eq!(Keys::label(&custom.attack), "J");
    }
}
