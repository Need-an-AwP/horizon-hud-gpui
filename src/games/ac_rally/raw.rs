use std::mem::size_of;

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub(crate) struct RawStaticPage {
    _unused_0: [u8; 68],
    pub(crate) car_model: [u16; 33],
    pub(crate) track: [u16; 33],
    pub(crate) player_name: [u16; 33],
    _unused_266: [u8; 254],
    pub(crate) track_spline_length: f32,
    _unused_524: [u8; 296],
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub(crate) struct RawPhysicsPage {
    pub(crate) packet_id: i32,
    pub(crate) gas: f32,
    pub(crate) brake: f32,
    pub(crate) fuel: f32,
    pub(crate) gear: i32,
    pub(crate) rpms: i32,
    pub(crate) steer_angle: f32,
    pub(crate) speed_kmh: f32,
    pub(crate) velocity: [f32; 3],
    pub(crate) acc_g: [f32; 3],
    pub(crate) wheel_slip: [f32; 4],
    pub(crate) wheel_load: [f32; 4],
    pub(crate) wheel_pressure: [f32; 4],
    pub(crate) wheel_angular_speed: [f32; 4],
    _unused_120: [u8; 32],
    pub(crate) tyre_core_temperature: [f32; 4],
    _unused_168: [u8; 16],
    pub(crate) suspension_travel: [f32; 4],
    _unused_200: [u8; 4],
    pub(crate) tc: f32,
    pub(crate) heading: f32,
    pub(crate) pitch: f32,
    pub(crate) roll: f32,
    _unused_220: [u8; 32],
    pub(crate) abs: f32,
    _unused_256: [u8; 32],
    pub(crate) air_temp: f32,
    pub(crate) road_temp: f32,
    pub(crate) local_angular_vel: [f32; 3],
    pub(crate) final_ff: f32,
    _unused_312: [u8; 36],
    pub(crate) brake_temp: [f32; 4],
    pub(crate) clutch: f32,
    _unused_368: [u8; 52],
    pub(crate) tyre_contact_point: [[f32; 3]; 4],
    pub(crate) tyre_contact_normal: [[f32; 3]; 4],
    pub(crate) tyre_contact_heading: [[f32; 3]; 4],
    pub(crate) brake_bias: f32,
    pub(crate) local_velocity: [f32; 3],
    _unused_580: [u8; 8],
    pub(crate) current_max_rpm: i32,
    pub(crate) mz: [f32; 4],
    pub(crate) fx: [f32; 4],
    pub(crate) fy: [f32; 4],
    pub(crate) slip_ratio: [f32; 4],
    pub(crate) slip_angle: [f32; 4],
    _unused_672: [u8; 40],
    pub(crate) water_temp: f32,
    _unused_716: [u8; 56],
    pub(crate) ignition_on: i32,
    pub(crate) starter_engine_on: i32,
    pub(crate) is_engine_running: i32,
    _unused_784: [u8; 4],
    pub(crate) slip_vibrations: f32,
    pub(crate) road_vibrations: f32,
    pub(crate) abs_vibrations: f32,
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub(crate) struct RawGraphicsPage {
    pub(crate) packet_id: i32,
    _unused_4: [u8; 8],
    pub(crate) current_time: [u16; 15],
    _unused_42: [u8; 114],
    pub(crate) distance_traveled: f32,
    _unused_160: [u8; 96],
    pub(crate) car_coordinates: [[f32; 3]; 60],
    _unused_976: [u8; 612],
}

const _: () = assert!(size_of::<RawStaticPage>() == 820);
const _: () = assert!(size_of::<RawPhysicsPage>() == 800);
const _: () = assert!(size_of::<RawGraphicsPage>() == 1588);

#[derive(Clone, Debug, Default)]
pub(crate) struct StaticData {
    pub(crate) car_model: String,
    pub(crate) track: String,
    pub(crate) player_name: String,
    pub(crate) track_spline_length: f32,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PhysicsData {
    pub(crate) packet_id: i32,
    pub(crate) gas: f32,
    pub(crate) brake: f32,
    pub(crate) fuel: f32,
    pub(crate) gear: i32,
    pub(crate) rpms: i32,
    pub(crate) steer_angle: f32,
    pub(crate) speed_kmh: f32,
    pub(crate) velocity: [f32; 3],
    pub(crate) acc_g: [f32; 3],
    pub(crate) wheel_slip: [f32; 4],
    pub(crate) wheel_load: [f32; 4],
    pub(crate) wheel_pressure: [f32; 4],
    pub(crate) wheel_angular_speed: [f32; 4],
    pub(crate) tyre_core_temperature: [f32; 4],
    pub(crate) suspension_travel: [f32; 4],
    pub(crate) tc: f32,
    pub(crate) heading: f32,
    pub(crate) pitch: f32,
    pub(crate) roll: f32,
    pub(crate) abs: f32,
    pub(crate) air_temp: f32,
    pub(crate) road_temp: f32,
    pub(crate) local_angular_vel: [f32; 3],
    pub(crate) final_ff: f32,
    pub(crate) brake_temp: [f32; 4],
    pub(crate) clutch: f32,
    pub(crate) tyre_contact_point: [[f32; 3]; 4],
    pub(crate) tyre_contact_normal: [[f32; 3]; 4],
    pub(crate) tyre_contact_heading: [[f32; 3]; 4],
    pub(crate) brake_bias: f32,
    pub(crate) local_velocity: [f32; 3],
    pub(crate) current_max_rpm: i32,
    pub(crate) mz: [f32; 4],
    pub(crate) fx: [f32; 4],
    pub(crate) fy: [f32; 4],
    pub(crate) slip_ratio: [f32; 4],
    pub(crate) slip_angle: [f32; 4],
    pub(crate) water_temp: f32,
    pub(crate) ignition_on: i32,
    pub(crate) starter_engine_on: i32,
    pub(crate) is_engine_running: i32,
    pub(crate) slip_vibrations: f32,
    pub(crate) road_vibrations: f32,
    pub(crate) abs_vibrations: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct GraphicsData {
    pub(crate) packet_id: i32,
    pub(crate) current_time: String,
    pub(crate) distance_traveled: f32,
    pub(crate) car_coordinates: [[f32; 3]; 60],
}

impl Default for GraphicsData {
    fn default() -> Self {
        Self {
            packet_id: 0,
            current_time: String::new(),
            distance_traveled: 0.0,
            car_coordinates: [[0.0; 3]; 60],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct AcRallySnapshot {
    pub(crate) static_page: StaticData,
    pub(crate) physics: PhysicsData,
    pub(crate) graphics: GraphicsData,
}

impl From<RawStaticPage> for StaticData {
    fn from(raw: RawStaticPage) -> Self {
        let car_model = raw.car_model;
        let track = raw.track;
        let player_name = raw.player_name;
        Self {
            car_model: decode_utf16(&car_model),
            track: decode_utf16(&track),
            player_name: decode_utf16(&player_name),
            track_spline_length: raw.track_spline_length,
        }
    }
}

impl From<RawPhysicsPage> for PhysicsData {
    fn from(raw: RawPhysicsPage) -> Self {
        Self {
            packet_id: raw.packet_id,
            gas: raw.gas,
            brake: raw.brake,
            fuel: raw.fuel,
            gear: raw.gear,
            rpms: raw.rpms,
            steer_angle: raw.steer_angle,
            speed_kmh: raw.speed_kmh,
            velocity: raw.velocity,
            acc_g: raw.acc_g,
            wheel_slip: raw.wheel_slip,
            wheel_load: raw.wheel_load,
            wheel_pressure: raw.wheel_pressure,
            wheel_angular_speed: raw.wheel_angular_speed,
            tyre_core_temperature: raw.tyre_core_temperature,
            suspension_travel: raw.suspension_travel,
            tc: raw.tc,
            heading: raw.heading,
            pitch: raw.pitch,
            roll: raw.roll,
            abs: raw.abs,
            air_temp: raw.air_temp,
            road_temp: raw.road_temp,
            local_angular_vel: raw.local_angular_vel,
            final_ff: raw.final_ff,
            brake_temp: raw.brake_temp,
            clutch: raw.clutch,
            tyre_contact_point: raw.tyre_contact_point,
            tyre_contact_normal: raw.tyre_contact_normal,
            tyre_contact_heading: raw.tyre_contact_heading,
            brake_bias: raw.brake_bias,
            local_velocity: raw.local_velocity,
            current_max_rpm: raw.current_max_rpm,
            mz: raw.mz,
            fx: raw.fx,
            fy: raw.fy,
            slip_ratio: raw.slip_ratio,
            slip_angle: raw.slip_angle,
            water_temp: raw.water_temp,
            ignition_on: raw.ignition_on,
            starter_engine_on: raw.starter_engine_on,
            is_engine_running: raw.is_engine_running,
            slip_vibrations: raw.slip_vibrations,
            road_vibrations: raw.road_vibrations,
            abs_vibrations: raw.abs_vibrations,
        }
    }
}

impl From<RawGraphicsPage> for GraphicsData {
    fn from(raw: RawGraphicsPage) -> Self {
        let current_time = raw.current_time;
        Self {
            packet_id: raw.packet_id,
            current_time: decode_utf16(&current_time),
            distance_traveled: raw.distance_traveled,
            car_coordinates: raw.car_coordinates,
        }
    }
}

fn decode_utf16(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}
