// Create a Interface Struct and add these methods

struct AfPacketInterface {
    socket: RawSocket,
    interface_name: String,
}

impl AfPacketInterface {
    pub fn new(interface_name: String) -> Result<Self, String> {
        let socket = RawSocket::new(interface_name)?;
        Ok(Self { socket, interface_name })
    }

    pub fn bind(&self) -> Result<(), String> {
        self.socket.bind()?;
        Ok(())
    }

    pub fn receive(&self) -> Result<Vec<u8>, String> {
        self.socket.receive()?;
    }
}