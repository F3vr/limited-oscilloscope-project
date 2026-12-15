use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::thread;
use serialport;
use bevy::prelude::*;
use serialport::{ClearBuffer, SerialPort, SerialPortInfo};

#[derive(Event)]
pub struct PortSelected {
    pub port: String,
}

#[derive(Resource)]
pub struct Voltage(pub Arc<Mutex<f32>>);

#[derive(Resource)]
pub struct CurrentPort(pub Arc<Mutex<bool>>);


pub fn plugin(app: &mut App) {
    app.add_systems(Startup, (setup));
    app.add_observer(port_read);
}

fn setup(
    mut commands: Commands,

) {
    commands.insert_resource(Voltage(Arc::new(Mutex::new(0.))));
    commands.insert_resource(CurrentPort(Arc::new(Mutex::new(false))));
}

fn port_read(
    event: On<PortSelected>,
    mut voltage: ResMut<Voltage>,
    mut current_port: ResMut<CurrentPort>
) {
    //a global resource for voltage
    let voltage: Arc<Mutex<f32>> = Arc::clone(&voltage.0);
    let port_name  = Arc::new(Mutex::new(event.port.clone()));
    //checks/ determines whether a port is connected
    let c_port = Arc::clone(&current_port.0);
    *c_port.lock().unwrap() = false;
    
    //creates a thread to read and send the data through the rest of the program
    thread::spawn(
        move || {
            match serialport::new(port_name.lock().expect("oh nooss").to_string(), 9600)
                .timeout(Duration::from_secs(2))
                .open()
            {
                Ok(mut port) => {
                    *c_port.lock().unwrap() = true;

                    while *c_port.lock().unwrap() {
                        let mut buffer: Vec<u8>= vec![0;32];

                        port.read(&mut buffer).expect("error reading to buf");
                        if !buffer.is_empty() {
                            let num = value_to_voltage(*buffer.first().unwrap());
                            port.clear(ClearBuffer::All).unwrap();
                            *voltage.lock().expect("uh ohss") = num;

                        } else {
                            break
                        }
                    }

                    println!("closing port: {}", port.name().unwrap());
                },
                Err(e) => {
                    println!("{} failed to open: {}", port_name.lock().unwrap(), e.description)
                }
            }
        }
    );
}

//converts the value to voltage
fn value_to_voltage(value: u8) -> f32 {
    5. * (value as f32) / (255.)
}

pub fn get_available_ports() -> Vec<SerialPortInfo> {
    let ports = serialport::available_ports().expect("no ports");
    ports
}
pub fn print_ports() {
    for p in get_available_ports() {
        println!("{}",p.port_name);
    }
}