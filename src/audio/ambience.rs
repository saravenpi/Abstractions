//! The air around the listener: wind, sea wash, rain, blowing dust, the small life singing and the
//! drone under water.

use super::dsp::filter::{Lag, Svf, pole};
use super::dsp::osc::{Phasor, sine};
use super::dsp::rand::Noise;
use super::shore::stereo;

/// Level of the wind at full strength. Measured, a gale and hard rain together sit near
/// -21 LUFS with it, under a ship at full throttle.
pub const WIND_LEVEL: f32 = 0.18;

/// Level of the sea wash at the water's edge.
pub const SEA_LEVEL: f32 = 0.355;

/// Level of the drone under water.
pub const DEEP_LEVEL: f32 = 0.6;

/// Level of the rain at its hardest, in the open.
pub const RAIN_LEVEL: f32 = 0.16;

/// Level of the rain drumming on the hull at its hardest, heard from the cabin.
pub const HULL_LEVEL: f32 = 0.25;

/// Level of the dust hiss at its thickest.
pub const DUST_LEVEL: f32 = 0.2;

/// Level of the small life singing at its fullest: a faint bed under the wind of a still meadow.
pub const CHIRR_LEVEL: f32 = 0.05;

/// Centre in hertz of the singing of small life: crickets and cicadas of home sing between 3 and 7 kHz.
const CHIRR_HZ: f32 = 4600.0;

/// Pulses per second of the singing by night, a trill, and by day, a buzz.
const TRILL: (f32, f32) = (12.0, 40.0);

/// Seconds of one call of the singing and the pause after it.
const CALL_SECONDS: f32 = 2.6;

/// Centre in hertz of the rain patter in the open and of its drum on the hull.
const RAIN_HZ: (f32, f32) = (2600.0, 650.0);

/// Centre in hertz of the dust hiss.
const DUST_HZ: f32 = 5200.0;

/// Corner in hertz of the sea colour between two waves and what a breaking wave adds, for
/// water and for molten rock: lava is a rumble with nothing above the bass.
const WASH_HZ: [(f32, f32); 2] = [(450.0, 1500.0), (55.0, 85.0)];

/// How many times louder than waves the molten shore is driven: so narrow a band of noise
/// carries little, and the rumble would be lost under the wind.
const MOLTEN_GAIN: f32 = 3.0;

/// Corner in hertz of the wind colour in calm air and what full wind adds, in the air of a
/// solid planet and in the deep air of a gas giant, which only roars low.
const WIND_HZ: [(f32, f32); 2] = [(240.0, 1000.0), (60.0, 160.0)];

/// Seconds between two waves washing ashore.
const WAVE_SECONDS: f32 = 8.3;

/// Seconds for the wind tone to wander up and back.
const GUST_SECONDS: f32 = 11.0;

/// Corner in hertz of the outside sounds heard in the open.
const OPEN_HZ: f32 = 14_000.0;

/// Corner in hertz of the outside sounds heard from under water.
const MUFFLED_HZ: f32 = 350.0;

/// How much of the full muffling a closed cabin gives.
const CABIN_MUFFLE: f32 = 0.7;

/// What the air sounds follow, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirCtl {
    /// Wind strength, already thinned by altitude.
    pub wind: f32,
    /// Shore closeness.
    pub shore: f32,
    /// Side the shore is on, from -1 (left) to 1 (right).
    pub shore_side: f32,
    /// Whether the shore is molten rock, which rumbles where water would wash.
    pub molten: bool,
    /// Whether the wind blows in the deep air of a gas giant, which only roars low.
    pub deep: bool,
    /// Depth under water.
    pub submerged: f32,
    /// 1 inside the ship cabin.
    pub cabin: f32,
    /// 1 in space, where nothing outside is heard.
    pub space: f32,
    /// How hard it rains.
    pub rain: f32,
    /// How much dust blows past.
    pub dust: f32,
    /// How loud the small life around is.
    pub chirr: f32,
    /// Daylight, which sets whether small life trills or buzzes.
    pub day: f32,
}

/// The ambience voices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    /// Wind colour, left and right.
    wind: [Svf; 2],
    /// Sea colour, left and right.
    sea: [Svf; 2],
    /// Rain colour, left and right.
    rain: [Svf; 2],
    /// Dust colour, left and right.
    dust: [Svf; 2],
    /// Under water drone colour.
    deep: Svf,
    /// Muffling of everything outside, left and right.
    muffle: [Lag; 2],
    /// Muffling coefficient.
    k: f32,
    /// Two independent noise sources.
    noise: [Noise; 2],
    /// Slow wander of the wind tone.
    gust: Phasor,
    /// The wave cycle.
    wave: Phasor,
    /// Colour of the singing of small life, left and right.
    chirr: [Svf; 2],
    /// The pulses of the singing.
    trill: Phasor,
    /// The calls of the singing.
    call: Phasor,
    /// Level of the singing now, from its pulses and its calls.
    gate: f32,
    /// Sample rate in hertz.
    rate: f32,
}

/// Returns the level of a wave at `turn` of its cycle: a swell that never quite dies.
fn surge(turn: f32) -> f32 {
    let up = 0.5 + 0.5 * sine(turn.fract());
    0.12 + 0.88 * up * up
}

impl Air {
    /// Builds silent ambience for a sample rate.
    pub fn new(rate: f32) -> Self {
        Self {
            wind: [Svf::default(); 2],
            sea: [Svf::default(); 2],
            rain: [Svf::default(); 2],
            dust: [Svf::default(); 2],
            deep: Svf::default(),
            muffle: [Lag::default(); 2],
            k: 1.0,
            noise: [Noise::new(0x1F2E_3D4C), Noise::new(0x7A6B_5C4D)],
            gust: Phasor(0.0),
            wave: Phasor(0.0),
            chirr: [Svf::default(); 2],
            trill: Phasor(0.0),
            call: Phasor(0.0),
            gate: 0.0,
            rate,
        }
    }

    /// Moves the pulses and the calls of the singing on by `dt` seconds: faster by day, and a call
    /// sings for half its cycle.
    fn sing(&mut self, ctl: &AirCtl, dt: f32) {
        let rate = TRILL.0 + (TRILL.1 - TRILL.0) * ctl.day;
        let pulse = 0.5 + 0.5 * sine(self.trill.tick(dt * rate));
        let call = (2.0 * sine(self.call.tick(dt / CALL_SECONDS))).clamp(0.0, 1.0);
        self.gate = pulse * pulse * call;
    }

    /// Retunes the filters. Call it every `dt` seconds, a few hundred times per second.
    pub fn tune(&mut self, ctl: &AirCtl, dt: f32) {
        let gust = sine(self.gust.tick(dt / GUST_SECONDS));
        let wave = self.wave.tick(dt / WAVE_SECONDS);
        let (calm, gale) = WIND_HZ[usize::from(ctl.deep)];
        for side in 0..2 {
            let lean = 1.0 + 0.2 * gust * (1.0 - 2.0 * side as f32);
            self.wind[side].tune((calm + gale * ctl.wind) * lean, 0.9, self.rate);
            let wash = surge(wave + 0.31 * side as f32);
            let (calm, breaking) = WASH_HZ[usize::from(ctl.molten)];
            self.sea[side].tune(calm + breaking * wash, 0.7, self.rate);
            let patter = RAIN_HZ.0 + (RAIN_HZ.1 - RAIN_HZ.0) * ctl.cabin;
            self.rain[side].tune(patter * lean, 1.2, self.rate);
            self.dust[side].tune(DUST_HZ * lean, 0.8, self.rate);
            self.chirr[side].tune(CHIRR_HZ * (1.0 + 0.04 * side as f32), 6.0, self.rate);
        }
        self.sing(ctl, dt);
        self.deep.tune(130.0, 0.8, self.rate);
        let closed = ctl.submerged.max(CABIN_MUFFLE * ctl.cabin);
        self.k = pole(OPEN_HZ * (MUFFLED_HZ / OPEN_HZ).powf(closed), self.rate);
    }

    /// Returns the rain and the dust of one side from the noise `raw`: what is heard in the open,
    /// and the drum of the rain on the hull, which the cabin does not muffle. Spiky noise makes
    /// the rain patter where the dust only hisses.
    fn weather(&mut self, side: usize, raw: f32, ctl: &AirCtl) -> (f32, f32) {
        let drops = self.rain[side].band(raw * raw.abs() * 2.0) * ctl.rain;
        let hiss = self.dust[side].band(raw) * ctl.dust * DUST_LEVEL;
        let open = drops * RAIN_LEVEL * (1.0 - ctl.cabin) + hiss;
        (open, drops * HULL_LEVEL * ctl.cabin)
    }

    /// Renders one stereo frame.
    pub fn frame(&mut self, ctl: &AirCtl) -> [f32; 2] {
        let raw = [self.noise[0].tick(), self.noise[1].tick()];
        let drone = self.deep.low(raw[0] + raw[1]) * ctl.submerged * DEEP_LEVEL;
        let blow = ctl.wind * ctl.wind.sqrt().sqrt() * WIND_LEVEL;
        let outside = 1.0 - ctl.space;
        let drive = if ctl.molten { MOLTEN_GAIN } else { 1.0 };
        let sea = stereo(ctl.shore_side, ctl.shore * SEA_LEVEL * drive);
        let mut out = [0.0; 2];
        for side in 0..2 {
            let (low, band) = self.wind[side].run(raw[side]);
            let wash = surge(self.wave.0 + 0.31 * side as f32) * sea[side];
            let (weather, hull) = self.weather(side, raw[1 - side], ctl);
            let song = self.chirr[side].band(raw[side]) * self.gate * ctl.chirr * CHIRR_LEVEL;
            let open = (low + 0.5 * band) * blow + self.sea[side].low(raw[1 - side]) * wash + song;
            let heard = self.muffle[side].to((open + weather) * outside, self.k);
            out[side] = heard + hull * outside + drone;
        }
        out
    }
}
