//! Type the X11 PRIMARY selection into the focused window when it is one line.

use std::process::ExitCode;

use clap::Parser;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::AtomEnum;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::protocol::xproto::CreateWindowAux;
use x11rb::protocol::xproto::EventMask;
use x11rb::protocol::xproto::KeyButMask;
use x11rb::protocol::xproto::KeyPressEvent;
use x11rb::protocol::xproto::KeyReleaseEvent;
use x11rb::protocol::xproto::WindowClass;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

#[derive(Parser)]
#[command(about = "Type the one-line X11 PRIMARY selection")]
struct Args {}

fn intern_atom(
    connection: &RustConnection,
    name: &[u8],
) -> Result<u32, String> {
    connection
        .intern_atom(false, name)
        .map_err(|error| error.to_string())?
        .reply()
        .map(|reply| reply.atom)
        .map_err(|error| error.to_string())
}

fn primary_text(
    connection: &RustConnection,
    screen: usize,
) -> Result<Vec<u8>, String> {
    let root = connection.setup().roots[screen].root;
    let window = connection
        .generate_id()
        .map_err(|error| error.to_string())?;
    let utf8 = intern_atom(connection, b"UTF8_STRING")?;
    let property = intern_atom(connection, b"_RUST_PRIMARY_SELECTION")?;
    connection
        .create_window(
            0,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )
        .map_err(|error| error.to_string())?
        .check()
        .map_err(|error| error.to_string())?;
    connection
        .convert_selection(
            window,
            AtomEnum::PRIMARY.into(),
            utf8,
            property,
            0u32,
        )
        .map_err(|error| error.to_string())?;
    connection.flush().map_err(|error| error.to_string())?;

    let mut selection = None;
    while selection.is_none() {
        if let Event::SelectionNotify(event) = connection
            .wait_for_event()
            .map_err(|error| error.to_string())?
        {
            if event.requestor == window
                && event.selection == AtomEnum::PRIMARY.into()
            {
                if event.property == 0 {
                    break;
                }
                selection = Some(
                    connection
                        .get_property(
                            false,
                            window,
                            property,
                            AtomEnum::ANY,
                            0,
                            u32::MAX,
                        )
                        .map_err(|error| error.to_string())?
                        .reply()
                        .map_err(|error| error.to_string())?
                        .value,
                );
            }
        }
    }
    let _ = connection.destroy_window(window);
    selection.ok_or_else(|| {
        "X11 PRIMARY selection owner did not provide UTF-8 text".into()
    })
}

fn keymap(connection: &RustConnection) -> Result<(u8, u8, Vec<u32>), String> {
    let setup = connection.setup();
    let first = setup.min_keycode;
    let count = setup.max_keycode - first + 1;
    let reply = connection
        .get_keyboard_mapping(first, count)
        .map_err(|error| error.to_string())?
        .reply()
        .map_err(|error| error.to_string())?;
    Ok((first, reply.keysyms_per_keycode, reply.keysyms))
}

fn send_key(
    connection: &RustConnection,
    root: u32,
    focus: u32,
    keycode: u8,
    shift: bool,
    down: bool,
) -> Result<(), String> {
    let state = if shift {
        KeyButMask::SHIFT
    } else {
        KeyButMask::default()
    };
    if down {
        connection
            .send_event(
                false,
                focus,
                EventMask::KEY_PRESS,
                KeyPressEvent {
                    response_type: 2,
                    detail: keycode,
                    sequence: 0,
                    time: 0,
                    root,
                    event: focus,
                    child: 0,
                    root_x: 0,
                    root_y: 0,
                    event_x: 0,
                    event_y: 0,
                    state,
                    same_screen: true,
                },
            )
            .map_err(|error| error.to_string())?;
    } else {
        connection
            .send_event(
                false,
                focus,
                EventMask::KEY_RELEASE,
                KeyReleaseEvent {
                    response_type: 3,
                    detail: keycode,
                    sequence: 0,
                    time: 0,
                    root,
                    event: focus,
                    child: 0,
                    root_x: 0,
                    root_y: 0,
                    event_x: 0,
                    event_y: 0,
                    state,
                    same_screen: true,
                },
            )
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn type_text(
    connection: &RustConnection,
    screen: usize,
    text: &str,
) -> Result<(), String> {
    let root = connection.setup().roots[screen].root;
    let focus = connection
        .get_input_focus()
        .map_err(|error| error.to_string())?
        .reply()
        .map_err(|error| error.to_string())?
        .focus;
    let (first, columns, symbols) = keymap(connection)?;
    let shift_key = symbols
        .chunks(columns as usize)
        .position(|row| row.first() == Some(&0xffe1))
        .map(|index| first + index as u8)
        .ok_or_else(|| "no Shift_L key in the X11 keyboard map".to_string())?;

    for character in text.chars() {
        if character == '\n' || character == '\r' {
            continue;
        }
        let codepoint = character as u32;
        let keysym = if codepoint > 0xff {
            0x0100_0000 | codepoint
        } else {
            codepoint
        };
        let found = symbols
            .chunks(columns as usize)
            .enumerate()
            .find_map(|(index, row)| {
                row.iter()
                    .position(|symbol| *symbol == keysym)
                    .map(|column| (first + index as u8, column == 1))
            })
            .ok_or_else(|| {
                format!("character {character:?} is not in the X11 keymap")
            })?;
        let (keycode, needs_shift) = found;
        if needs_shift {
            send_key(connection, root, focus, shift_key, false, true)?;
        }
        send_key(connection, root, focus, keycode, needs_shift, true)?;
        send_key(connection, root, focus, keycode, needs_shift, false)?;
        if needs_shift {
            send_key(connection, root, focus, shift_key, false, false)?;
        }
    }
    connection.flush().map_err(|error| error.to_string())
}

fn run() -> Result<ExitCode, String> {
    let _ = Args::parse();
    let (connection, screen) =
        RustConnection::connect(None).map_err(|error| error.to_string())?;
    let text = primary_text(&connection, screen)?;
    let text = String::from_utf8(text).map_err(|error| error.to_string())?;
    if text.lines().count() <= 1 {
        type_text(&connection, screen, &text)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("paste-primary-if-oneline: {error}");
            ExitCode::FAILURE
        }
    }
}
