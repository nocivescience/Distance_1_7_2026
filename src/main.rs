use macroquad::prelude::*;

#[macroquad::main("Distancia entre dos puntos")]
async fn main() {
    let mut punto1: Option<Vec2> = None;
    let mut punto2: Option<Vec2> = None;

    loop {
        clear_background(BLACK);

        // Clic izquierdo
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let p = vec2(mx, my);

            if punto1.is_none() {
                punto1 = Some(p);
            } else if punto2.is_none() {
                punto2 = Some(p);
            }
        }

        // Borrar con la tecla B
        if is_key_pressed(KeyCode::B) {
            punto1 = None;
            punto2 = None;
        }

        // Dibujar primer punto
        if let Some(p) = punto1 {
            draw_circle(p.x, p.y, 6.0, RED);
        }

        // Dibujar segundo punto
        if let Some(p) = punto2 {
            draw_circle(p.x, p.y, 6.0, GREEN);
        }

        // Línea y distancia
        if let (Some(p1), Some(p2)) = (punto1, punto2) {
            draw_line(p1.x, p1.y, p2.x, p2.y, 2.0, WHITE);

            let distancia = p1.distance(p2);
            let coseno = (p2.x - p1.x) / distancia;
            let seno = (p2.y - p1.y) / distancia;

            draw_text(
                &format!("Distancia: {:.2} px", distancia),
                20.0,
                30.0,
                30.0,
                YELLOW,
            );
            draw_text(
                &format!("Coseno: {:.2}", coseno),
                20.0,
                60.0,
                30.0,
                YELLOW,
            );
            draw_text(
                &format!("Seno: {:.2}", seno),
                20.0,
                90.0,
                30.0,
                RED,
            );
        }

        draw_text(
            "Click: definir puntos | B: borrar",
            20.0,
            screen_height() - 20.0,
            24.0,
            GRAY,
        );

        next_frame().await;
    }
}