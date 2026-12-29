use macroquad::prelude::*;

const PASSO: f32 = 4.0; // tamanho de cada quadrado do terreno
const BLOCO: i32 = 16; // quadrados por pedaço de malha

struct Recurso {
    pos: Vec3,
    restante: u32,
    arbusto: bool,
}

struct Jogador {
    pos: Vec3,
    vy: f32,
    vida: f32,
    fome: f32,
    sede: f32,
    estamina: f32,
    espera: f32, // tempo até a estamina voltar a subir
    madeira: u32,
}

impl Jogador {
    fn novo() -> Self {
        // caminha do centro até achar a praia
        let mut z: f32 = 0.0;
        while altura(0.0, z) > 1.2 && z < 250.0 {
            z += 1.0;
        }
        Jogador {
            pos: vec3(0.0, altura(0.0, z), z),
            vy: 0.0,
            vida: 100.0,
            fome: 85.0,
            sede: 85.0,
            estamina: 100.0,
            espera: 0.0,
            madeira: 0,
        }
    }
}

fn hash(x: i32, z: i32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((z as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

fn ruido(x: f32, z: f32) -> f32 {
    let (xi, zi) = (x.floor() as i32, z.floor() as i32);
    let (mut fx, mut fz) = (x - x.floor(), z - z.floor());
    fx = fx * fx * (3.0 - 2.0 * fx);
    fz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash(xi, zi) + (hash(xi + 1, zi) - hash(xi, zi)) * fx;
    let b = hash(xi, zi + 1) + (hash(xi + 1, zi + 1) - hash(xi, zi + 1)) * fx;
    a + (b - a) * fz
}

fn altura(x: f32, z: f32) -> f32 {
    let d = (x * x + z * z).sqrt() / 240.0;
    let n = ruido(x / 60.0, z / 60.0)
        + ruido(x / 22.0, z / 22.0) * 0.35
        + ruido(x / 9.0, z / 9.0) * 0.1;
    ((1.0 - d * d) * 5.0 + (n - 0.7) * 18.0 * (1.0 - d).max(0.0)).max(-4.0)
}

fn cor_do_chao(h: f32) -> Color {
    if h < 1.4 {
        Color::from_rgba(218, 196, 140, 255)
    } else if h < 9.0 {
        Color::from_rgba(92, 148, 66, 255)
    } else if h < 13.0 {
        Color::from_rgba(128, 118, 104, 255)
    } else {
        Color::from_rgba(235, 240, 245, 255)
    }
}

fn triangulo(v: &mut Vec<Vertex>, a: Vec3, b: Vec3, c: Vec3) {
    let sol = vec3(0.4, 0.8, 0.3).normalize();
    let normal = (b - a).cross(c - a).normalize();
    let luz = 0.45 + 0.55 * normal.dot(sol).max(0.0);
    let base = cor_do_chao((a.y + b.y + c.y) / 3.0);
    let cor = Color::new(base.r * luz, base.g * luz, base.b * luz, 1.0);
    for p in [a, b, c] {
        v.push(Vertex::new2(p, vec2(0.0, 0.0), cor));
    }
}

// Várias malhas pequenas: o macroquad limita o tamanho de cada desenho
fn criar_terreno() -> Vec<Mesh> {
    let mut malhas = Vec::new();
    let ponto = |i: i32, j: i32| {
        let (x, z) = (i as f32 * PASSO, j as f32 * PASSO);
        vec3(x, altura(x, z), z)
    };
    for bz in -4..4 {
        for bx in -4..4 {
            let mut v = Vec::new();
            for j in bz * BLOCO..(bz + 1) * BLOCO {
                for i in bx * BLOCO..(bx + 1) * BLOCO {
                    triangulo(&mut v, ponto(i, j), ponto(i, j + 1), ponto(i + 1, j));
                    triangulo(&mut v, ponto(i + 1, j), ponto(i, j + 1), ponto(i + 1, j + 1));
                }
            }
            let indices = (0..v.len() as u16).collect();
            malhas.push(Mesh { vertices: v, indices, texture: None });
        }
    }
    malhas
}

fn criar_recursos() -> Vec<Recurso> {
    (0..1400)
        .filter_map(|i| {
            let x = (hash(i, 11) - 0.5) * 440.0;
            let z = (hash(i, 57) - 0.5) * 440.0;
            let h = altura(x, z);
            let arbusto = i % 4 == 0;
            (h > 1.6 && h < 9.0).then(|| Recurso {
                pos: vec3(x, h, z),
                restante: if arbusto { 3 } else { 5 },
                arbusto,
            })
        })
        .collect()
}

fn barra(y: f32, nome: &str, valor: f32, cor: Color) {
    draw_rectangle(12.0, y, 200.0, 16.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(12.0, y, 2.0 * valor, 16.0, cor);
    draw_text(&format!("{nome} {valor:.0}"), 18.0, y + 13.0, 18.0, WHITE);
}

fn botao(centro: Vec2, raio: f32, nome: &str) {
    draw_circle(centro.x, centro.y, raio, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_circle_lines(centro.x, centro.y, raio, 2.0, WHITE);
    let largura = measure_text(nome, None, 18, 1.0).width;
    draw_text(nome, centro.x - largura / 2.0, centro.y + 6.0, 18.0, WHITE);
}

#[macroquad::main("Era Selvagem")]
async fn main() {
    let terreno = criar_terreno();
    let mut recursos = criar_recursos();
    let mut j = Jogador::novo();
    let mut giro: f32 = std::f32::consts::PI; // olhando para o centro da ilha
    let mut mouse_antes = mouse_position().0;

    // toque: dedo do joystick e dedo que gira a câmera
    simulate_mouse_with_touch(false);
    let mut joy: Option<u64> = None;
    let mut olhar: Option<(u64, f32)> = None;
    let mut alavanca = Vec2::ZERO;

    loop {
        let dt = get_frame_time().min(0.05);
        let (larg, alt) = (screen_width(), screen_height());
        let raio = (larg.min(alt) * 0.14).clamp(40.0, 80.0);
        let br = raio * 0.75;
        let centro = vec2(raio + 24.0, alt - raio - 30.0);
        let b_usar = vec2(larg - br - 20.0, alt - br - 30.0);
        let b_pular = vec2(larg - br - 20.0, alt - br * 3.0 - 46.0);
        let mut usar = is_key_pressed(KeyCode::E);
        let mut pular = is_key_pressed(KeyCode::Space);

        for t in touches() {
            match t.phase {
                TouchPhase::Started => {
                    if t.position.distance(centro) < raio * 1.8 {
                        joy = Some(t.id);
                    } else if t.position.distance(b_usar) < br * 1.3 {
                        usar = true;
                    } else if t.position.distance(b_pular) < br * 1.3 {
                        pular = true;
                    } else {
                        olhar = Some((t.id, t.position.x));
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some((id, x)) = olhar {
                        if id == t.id {
                            giro -= (t.position.x - x) * 0.008;
                            olhar = Some((id, t.position.x));
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if joy == Some(t.id) {
                        joy = None;
                    }
                    if matches!(olhar, Some((id, _)) if id == t.id) {
                        olhar = None;
                    }
                }
            }
            if joy == Some(t.id) {
                alavanca = ((t.position - centro) / raio).clamp_length_max(1.0);
            }
        }
        if joy.is_none() {
            alavanca = Vec2::ZERO;
        }

        // câmera: arraste com o mouse ou use as setas
        let mouse_x = mouse_position().0;
        if is_mouse_button_down(MouseButton::Left) {
            giro -= (mouse_x - mouse_antes) * 0.006;
        }
        mouse_antes = mouse_x;
        if is_key_down(KeyCode::Left) {
            giro += 2.0 * dt;
        }
        if is_key_down(KeyCode::Right) {
            giro -= 2.0 * dt;
        }
        let frente = vec3(giro.sin(), 0.0, giro.cos());
        let direita = vec3(-giro.cos(), 0.0, giro.sin());

        if j.vida > 0.0 {
            let mut mov = frente * -alavanca.y + direita * alavanca.x;
            if is_key_down(KeyCode::W) { mov += frente; }
            if is_key_down(KeyCode::S) { mov -= frente; }
            if is_key_down(KeyCode::D) { mov += direita; }
            if is_key_down(KeyCode::A) { mov -= direita; }
            let andando = mov.length() > 0.15;
            let quer_correr = is_key_down(KeyCode::LeftShift) || alavanca.length() > 0.95;
            let correndo = andando && quer_correr && j.estamina > 3.0;

            let mut vel = 4.1;
            if correndo {
                vel *= 1.65;
                j.estamina -= 14.0 * dt;
                j.espera = 1.0;
            }
            if andando {
                j.pos += mov.normalize() * vel * dt;
            }

            let chao = altura(j.pos.x, j.pos.z).max(-0.9);
            let no_chao = j.pos.y <= chao + 0.15 && j.vy <= 0.0;
            if no_chao && pular && j.estamina > 8.0 {
                j.vy = 6.2;
                j.estamina -= 8.0;
                j.espera = 1.0;
            } else if no_chao {
                j.pos.y = chao;
                j.vy = 0.0;
            }
            j.vy -= 18.0 * dt;
            j.pos.y = (j.pos.y + j.vy * dt).max(chao);

            // sobrevivência, com as mesmas taxas do jogo original
            let gasto = if correndo { 1.6 } else { 1.0 };
            j.fome = (j.fome - 0.04 * gasto * dt).max(0.0);
            j.sede = (j.sede - 0.065 * if correndo { 1.4 } else { 1.0 } * dt).max(0.0);
            j.espera -= dt;
            if j.espera <= 0.0 {
                let fraco = if j.sede < 10.0 || j.fome < 5.0 { 0.4 } else { 1.0 };
                j.estamina = (j.estamina + 15.0 * fraco * dt).min(100.0);
            }
            if j.fome <= 0.0 || j.sede <= 0.0 {
                j.vida = (j.vida - dt).max(0.0);
            }
            // beber: usar dentro da água rasa
            if usar && chao < 0.0 {
                j.sede = (j.sede + 20.0).min(100.0);
            }
        } else if usar || is_key_pressed(KeyCode::R) {
            j = Jogador::novo();
            usar = false;
        }

        // recurso mais próximo
        let perto = recursos.iter().position(|r| r.restante > 0 && r.pos.distance(j.pos) < 2.5);
        if let Some(i) = perto {
            if usar && j.vida > 0.0 {
                let r = &mut recursos[i];
                r.restante -= 1;
                if r.arbusto {
                    j.fome = (j.fome + 8.0).min(100.0);
                    j.sede = (j.sede + 10.0).min(100.0);
                    j.vida = (j.vida + 2.0).min(100.0);
                } else {
                    j.madeira += 3;
                }
            }
        }

        clear_background(Color::from_rgba(135, 196, 232, 255));
        set_camera(&Camera3D {
            position: j.pos - frente * 9.0 + vec3(0.0, 5.0, 0.0),
            target: j.pos + vec3(0.0, 1.4, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        });

        for m in &terreno {
            draw_mesh(m);
        }
        draw_plane(vec3(0.0, 0.0, 0.0), vec2(600.0, 600.0), None, Color::new(0.08, 0.38, 0.55, 1.0));

        for r in recursos.iter().filter(|r| r.restante > 0 && r.pos.distance(j.pos) < 110.0) {
            if r.arbusto {
                draw_cube(r.pos + vec3(0.0, 0.45, 0.0), vec3(1.1, 0.9, 1.1), None, DARKGREEN);
                draw_cube(r.pos + vec3(0.0, 0.95, 0.0), vec3(0.3, 0.2, 0.3), None, RED);
            } else {
                draw_cube(r.pos + vec3(0.0, 1.5, 0.0), vec3(0.5, 3.0, 0.5), None, BROWN);
                draw_cube(r.pos + vec3(0.0, 3.8, 0.0), vec3(2.6, 2.0, 2.6), None, DARKGREEN);
            }
        }

        // personagem provisório
        draw_cube(j.pos + vec3(0.0, 0.75, 0.0), vec3(0.6, 1.5, 0.4), None, ORANGE);
        draw_cube(j.pos + vec3(0.0, 1.75, 0.0), vec3(0.45, 0.45, 0.45), None, BEIGE);

        set_default_camera();
        barra(12.0, "Vida", j.vida, RED);
        barra(32.0, "Fome", j.fome, ORANGE);
        barra(52.0, "Sede", j.sede, BLUE);
        barra(72.0, "Estamina", j.estamina, DARKGREEN);
        draw_text(&format!("Madeira: {}", j.madeira), 12.0, 110.0, 24.0, WHITE);

        // controles na tela
        draw_circle(centro.x, centro.y, raio, Color::new(0.0, 0.0, 0.0, 0.3));
        draw_circle_lines(centro.x, centro.y, raio, 2.0, WHITE);
        let pino = centro + alavanca * raio;
        draw_circle(pino.x, pino.y, raio * 0.4, Color::new(1.0, 1.0, 1.0, 0.7));
        botao(b_usar, br, "USAR");
        botao(b_pular, br, "PULAR");

        if perto.is_some() {
            draw_text("USAR: coletar", larg / 2.0 - 75.0, alt / 2.0 + 80.0, 28.0, WHITE);
        }
        if j.vida <= 0.0 {
            draw_text("Você morreu", larg / 2.0 - 75.0, alt / 2.0 - 20.0, 32.0, WHITE);
            draw_text("Toque em USAR", larg / 2.0 - 85.0, alt / 2.0 + 16.0, 28.0, WHITE);
        }

        next_frame().await
    }
}
