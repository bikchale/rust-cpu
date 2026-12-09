use crossterm::event::{
  self, Event, KeyCode, KeyEventKind, KeyModifiers
};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};

pub struct RawMode;

impl RawMode {
  pub fn new() -> std::io::Result<Self> {
    enable_raw_mode()?;
    Ok(Self)
  }
}

impl Drop for RawMode {
  fn drop(&mut self) {
    let _ = disable_raw_mode();
  }
}

pub fn read_key() -> std::io::Result<Option<u16>> {
  if !event::poll(std::time::Duration::ZERO)? {
    return Ok(None);
  }

  if let Event::Key(key_event) = event::read()? {
    if key_event.kind != KeyEventKind::Press {
      return Ok(None);
    }

    if key_event.modifiers.contains(KeyModifiers::CONTROL)
      && key_event.code == KeyCode::Char('c')
    {
      return Ok(None);
    }

    let value: u16 = match key_event.code {
      KeyCode::Char(c) => {/*println!("received {c}"); */c as u16},
      KeyCode::Enter => 10,
      KeyCode::Backspace => 8,
      KeyCode::Tab => 9,
      KeyCode::Esc => 27,
      KeyCode::Up => 1000,
      KeyCode::Down => 1001,
      KeyCode::Left => 1002,
      KeyCode::Right => 1003,
      _ => return Ok(None),
    };

    return Ok(Some(value));
  }

  Ok(None)
}
