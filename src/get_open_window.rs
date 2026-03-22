use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt, EventMask};
use x11rb::rust_connection::RustConnection;

struct ConnManager {
    conn: RustConnection,
    root: u32,
}

struct Atoms {
    net_active_window: u32,
    wm_class: u32,
    net_wm_name: u32,
    utf8_string: u32,
}

impl Atoms {
    // initialize states for needed window values
    fn new(connmanager: &ConnManager) -> Result<Self, Box<dyn std::error::Error>> {
        let net_active_window = connmanager.get_atom("_NET_ACTIVE_WINDOW")?;
        let wm_class = connmanager.get_atom("WM_CLASS")?;
        let net_wm_name = connmanager.get_atom("_NET_WM_NAME")?;
        let utf8_string = connmanager.get_atom("UTF8_STRING")?;

        Ok(Self {
            net_active_window,
            wm_class,
            net_wm_name,
            utf8_string,
        })
    }
}

impl ConnManager {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = RustConnection::connect(None)?;
        let screen = &conn.setup().roots[screen_num];
        let root = screen.root;

        Ok(Self { conn, root })
    }

    fn get_atom(&self, property: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let atom_id = self
            .conn
            .intern_atom(false, property.as_bytes())?
            .reply()?
            .atom;

        Ok(atom_id)
    }

    fn get_window_id(&mut self, atoms: &Atoms) -> Result<u32, Box<dyn std::error::Error>> {
        // sends the get_property cookie and waits for the reply (GetPropertyReply)
        let reply = self
            .conn
            .get_property(
                false,
                self.root,
                atoms.net_active_window,
                x11rb::protocol::xproto::AtomEnum::WINDOW,
                0,
                1,
            )?
            .reply()?;

        // converts GetPropertyReply into an id number
        let id = reply
            .value32()
            .and_then(|mut it| it.next())
            .ok_or("No active window id")?;

        Ok(id)
    }

    fn get_window_class(
        &mut self,
        atoms: &Atoms,
        id: u32,
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        // gets atom id for wm_class
        let wm_class = atoms.wm_class;

        // sends the get_property cookie and waits for the reply (GetPropertyReply)
        let reply = self
            .conn
            .get_property(
                false,
                id,
                wm_class,
                x11rb::protocol::xproto::AtomEnum::STRING,
                0,
                1024,
            )?
            .reply()?;

        // grabbing its byte values
        let bytes = reply.value;

        // formats and arranges the bytes
        let parts: Vec<&[u8]> = bytes.split(|b| *b == 0).collect();

        // converts the bytes into a readable string
        if parts.len() >= 2 {
            Ok(Some(String::from_utf8_lossy(parts[1]).to_string()))
        } else {
            Ok(None)
        }
    }

    fn get_window_name(
        &mut self,
        atoms: &Atoms,
        id: u32,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // sends the get_property cookie and waits for the reply (GetPropertyReply)
        let reply = self
            .conn
            .get_property(false, id, atoms.net_wm_name, atoms.utf8_string, 0, u32::MAX)?
            .reply()?;

        let name = String::from_utf8(reply.value)?;

        Ok(name)
    }
    fn update_window(&mut self, atoms: &Atoms) -> Result<String, Box<dyn std::error::Error>>{
        let id = self.get_window_id(atoms)?;
        let window = self
            .get_window_class(atoms, id)?
            .or_else(|| self.get_window_name(atoms, id).ok())
            .unwrap_or_else(|| "Unknown".to_string());

        Ok(window)
    }
}
pub fn listen_changes<F>(mut on_change: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(String),
{
    let mut conn_state = ConnManager::new()?;
    let atoms = Atoms::new(&conn_state)?;

    conn_state.conn.change_window_attributes(
        conn_state.root,
        &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )?;
    conn_state.conn.flush()?;

    // callback to run once a change is detected
    on_change(conn_state.update_window(&atoms)?);

    loop {
        if let Event::PropertyNotify(e) = conn_state.conn.wait_for_event()? {
            // PropertyNotify sends an event (e) for what changed in the window
            // this checks if the changed part of the window is the active one:
            if e.window == conn_state.root && e.atom == atoms.net_active_window {
                on_change(conn_state.update_window(&atoms)?);
            }
        }
    }
}
