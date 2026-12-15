use bevy::prelude::*;
use super::port::Voltage;
use std::sync::Arc;


const GREEN: Color = Color::hsla(105.,1.,0.5,1.);
const X_SCALE : f32 = 5.;
const Y_SCALE : f32 = 50.;
const SIZE: usize = 200;
const MAX_VOLTAGE: f32 = 5.;

const X_OFFSET: f32 = (SIZE as f32) * X_SCALE /  2.;
const Y_OFFSET: f32 = (Y_SCALE * MAX_VOLTAGE) / 2.;

const TEXT_OFFSET: f32 = 20.;

#[derive(Resource)]
pub struct XScale(pub f32);

#[derive(Resource)]
pub struct YScale(pub f32);

#[derive(Resource, Clone)]
struct Cursor(usize);

#[derive(Resource, Clone)]
struct Positions(Vec<Option<Vec2>>);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup.chain());
    app.add_systems(Update, (update_positions, draw, draw_markers).chain());
}

fn setup(
    mut commands: Commands
) {
    commands.insert_resource(Positions(vec![None;SIZE]));
    commands.insert_resource(XScale(X_SCALE));
    commands.insert_resource(YScale(Y_SCALE));
    commands.insert_resource(Cursor(0));;
}
//draw function that allows visualization of the voltage value over time
fn draw(
    mut gizmos: Gizmos,
    positions: ResMut<Positions>,
    cursor: Res<Cursor>,
) {
    let positions : Vec<Vec2> = positions.0
        .clone()
        .iter_mut()
        .filter(|p|p.is_some())
        .map(|p| p.unwrap())
        .collect();

    gizmos.linestrip_2d(positions, GREEN);
    gizmos.line_2d(Vec2::new(((cursor.0) as f32) * X_SCALE -X_OFFSET -X_SCALE,Y_OFFSET), Vec2::new((cursor.0 as f32) * X_SCALE -X_OFFSET,-Y_OFFSET), GREEN);
}

//draws the markers
fn draw_markers(
    mut gizmos: Gizmos
) {
    gizmos.text_2d(Isometry2d::from_xy(-(X_SCALE*(SIZE as f32))/2. - TEXT_OFFSET, Y_OFFSET), "5V", 10., Vec2::ZERO, GREEN);
    gizmos.text_2d(Isometry2d::from_xy(-(X_SCALE*(SIZE as f32))/2. - TEXT_OFFSET,-Y_OFFSET), "0V", 10., Vec2::ZERO, GREEN);
}


//update the positions that will be drawn in the linestrip
fn update_positions(
    voltage: Res<Voltage>,
    mut positions: ResMut<Positions>,
    mut cursor: ResMut<Cursor>
)
{
    let voltage = Arc::clone(&voltage.0);

    positions.0[cursor.0] = Some(Vec2::new(0., *voltage.lock().unwrap() * Y_SCALE - Y_OFFSET));

    cursor.0 += 1;

    if cursor.0 >= SIZE {
        cursor.0 = 0;
    }

    for (key, mut pos) in positions.0.iter_mut().enumerate() {
        match pos {
            Some(pos) => {
                pos.x = ((key as f32) * X_SCALE) - X_OFFSET;
            }
            None => ()
        }
    }
}