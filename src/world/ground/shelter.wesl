// The light a sheltered fragment of ground gets: a pit, a cut or a hollow sees only part of the sky, and
// in place of the rest it sees its own walls, lit by the sun and the sky and coloured as the ground is.
//
// The mesh carries the share of the sky each vertex sees, worked out on the CPU from the real shape of the
// ground around it (`ground/shelter.rs`). The light of the place already gives the fragment the whole sky
// and the far ground; this takes back the share of the sky the walls hide and gives the light the walls
// send in its place. A pit floor in shade then reads as soil in the light of soil, not as soil in the blue
// of the open sky.

import bevy_pbr::render::pbr_types::PbrInput;
import bevy_pbr::render::mesh_view_bindings::view;
import package::render::daylight::{Place, bounce_of, ground_of, height_at, hemisphere, light_at, sky_response};

// Returns the light to add to a fragment `input` of `place`, whose sun the clouds let through by `cloud`,
// that sees `open` of the sky.
fn sheltered(input: PbrInput, place: Place, cloud: f32, open: f32) -> vec3<f32> {
    if (place.air.z <= 0.0 || open >= 1.0) {
        return vec3<f32>(0.0);
    }
    let at = height_at(place, input.world_position.xyz);
    let here = light_at(place, at.x, at.y);
    let sun = here.sun * cloud;
    let up = normalize(input.world_position.xyz - place.centre.xyz);
    let far = bounce_of(ground_of(place), sun, at.x, here.sky);
    let sky = hemisphere(here.sky, far, dot(input.N, up));
    let walls = bounce_of(input.material.base_color.rgb, sun, at.x, here.sky);
    let hidden = 1.0 - clamp(open, 0.0, 1.0);
    return (walls - sky) * hidden * sky_response(input) * view.exposure;
}
