use crate::{
    backend::{Backend, KeyEvent},
    config::{config, Key},
    mode::{Mode, ModeTransition},
    render::render_free,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_key<B: Backend>(
    width: u32,
    height: u32,
    key: &KeyEvent,
    backend: &mut B,
    x: u32,
    y: u32,
    speed: u32,
    dragging: bool,
) -> anyhow::Result<ModeTransition> {
    if dragging {
        return match key {
            KeyEvent::Close | KeyEvent::Click | KeyEvent::DoubleClick => {
                backend.release_hold()?;
                Ok(ModeTransition::Exit)
            }
            KeyEvent::Undo | KeyEvent::Char('/') => {
                backend.release_hold()?;
                Ok(ModeTransition::Replace(Mode::Free {
                    x,
                    y,
                    speed,
                    dragging: false,
                }))
            }
            KeyEvent::Char(ch) => handle_char(width, height, *ch, backend, x, y, speed, true),
            _ => Ok(ModeTransition::Stay),
        };
    }
    match key {
        KeyEvent::Close => Ok(ModeTransition::Exit),
        KeyEvent::Undo => Ok(ModeTransition::Back),
        KeyEvent::Click => {
            backend.click(x, y)?;
            Ok(ModeTransition::Exit)
        }
        KeyEvent::DoubleClick => {
            backend.double_click(x, y)?;
            Ok(ModeTransition::Exit)
        }
        KeyEvent::TripleClick => {
            backend.triple_click(x, y)?;
            Ok(ModeTransition::Exit)
        }
        KeyEvent::RightClick => {
            backend.right_click(x, y)?;
            Ok(ModeTransition::Exit)
        }
        KeyEvent::MiddleClick => {
            backend.middle_click(x, y)?;
            Ok(ModeTransition::Exit)
        }
        KeyEvent::Hover => {
            backend.hover(x, y)?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::ClickStay => {
            backend.click_stay(x, y)?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::ScrollUp => {
            backend.scroll_up()?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::ScrollDown => {
            backend.scroll_down()?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::ScrollLeft => {
            backend.scroll_left()?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::ScrollRight => {
            backend.scroll_right()?;
            Ok(ModeTransition::Redraw)
        }
        KeyEvent::Hint => Ok(super::hint::enter(backend, width, height)),
        KeyEvent::Char('/') => {
            backend.press_hold(x, y)?;
            Ok(ModeTransition::Replace(Mode::Free {
                x,
                y,
                speed,
                dragging: true,
            }))
        }
        KeyEvent::Char(ch) => handle_char(width, height, *ch, backend, x, y, speed, false),
        _ => Ok(ModeTransition::Stay),
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_char<B: Backend>(
    width: u32,
    height: u32,
    ch: char,
    backend: &mut B,
    x: u32,
    y: u32,
    speed: u32,
    dragging: bool,
) -> anyhow::Result<ModeTransition> {
    let free = &config().free;
    // Modifiers on a movement key: Ctrl (arrives as the C0 code, 0x01 =
    // Ctrl+A) steps by precise_speed; Shift (arrives uppercase) steps by half
    // the current speed. Neither changes the speed itself.
    let (base, step) = match ch as u32 {
        code @ 0x01..=0x1A => (char::from(b'a' + code as u8 - 1), free.precise_speed.max(1)),
        _ => {
            let lower = ch.to_lowercase().next().unwrap_or(ch);
            if lower != ch {
                (lower, (speed / 2).max(1))
            } else {
                (ch, speed)
            }
        }
    };
    let pressed = Key::Char(base);
    let step = step as i32;

    let (dx, dy) = if pressed == free.left {
        (-step, 0)
    } else if pressed == free.right {
        (step, 0)
    } else if pressed == free.up {
        (0, -step)
    } else if pressed == free.down {
        (0, step)
    } else {
        (0, 0)
    };

    if dx != 0 || dy != 0 {
        let max_x = width.saturating_sub(1) as i32;
        let max_y = height.saturating_sub(1) as i32;
        let new_x = (x as i32 + dx).clamp(0, max_x) as u32;
        let new_y = (y as i32 + dy).clamp(0, max_y) as u32;
        backend.move_mouse(new_x, new_y)?;
        return Ok(ModeTransition::Replace(Mode::Free {
            x: new_x,
            y: new_y,
            speed,
            dragging,
        }));
    }

    if pressed == free.fast {
        let new_speed = scale_speed(speed, free.fast_multiplier);
        return Ok(ModeTransition::Replace(Mode::Free {
            x,
            y,
            speed: new_speed,
            dragging,
        }));
    }

    if pressed == free.slow {
        let factor = if free.slow_multiplier > 0.0 {
            1.0 / free.slow_multiplier
        } else {
            1.0
        };
        let new_speed = scale_speed(speed, factor);
        return Ok(ModeTransition::Replace(Mode::Free {
            x,
            y,
            speed: new_speed,
            dragging,
        }));
    }

    Ok(ModeTransition::Stay)
}

fn scale_speed(speed: u32, factor: f32) -> u32 {
    let free = &config().free;
    let min = free.min_speed.max(1);
    let max = free.max_speed.max(min);
    let scaled = ((speed as f32) * factor).round() as i64;
    scaled.clamp(min as i64, max as i64) as u32
}

pub(super) fn draw<B: Backend>(
    backend: &mut B,
    pixels: &mut [u8],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    speed: u32,
) -> anyhow::Result<()> {
    render_free(pixels, width, height, x, y, speed);
    backend.present(pixels, width, height)
}
