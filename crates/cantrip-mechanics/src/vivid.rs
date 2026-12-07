//! Vivid (an ability word, CR 207.2c): "the number of colors among permanents you control". Colors are white, blue, black, red
//! and green, so colorless is no color (CR 105.1, 105.2c), and a land is colorless unless something makes it a color. Shinestriker
//! draws that many cards; Rime Chill and Wildvine Pummeler cost that much less.

use cantrip_api::*;

/// The colors among the permanents `player` controls (CR 105.2), each as the layers make it now.
pub fn colors(q: &dyn Query, player: PlayerId) -> ColorSet {
    q.permanents_of(player).into_iter().fold(ColorSet::NONE, |set, id| ColorSet(set.0 | q.chars(id).colors.0))
}

/// How many colors are among the permanents `player` controls, from 0 to 5.
pub fn count(q: &dyn Query, player: PlayerId) -> u8 {
    colors(q, player).iter().count() as u8
}

/// `colors` asked inside the layers, where a static ability reads a `LayerQuery` and not a finished `Query`: the colors among the
/// permanents `player` controls (CR 105.2), each as the layers before the one being applied make it - layer 5 settles colors, so
/// a power and toughness effect (layer 7) sees every color-changing effect. Squawkroaster's power and Faeburrow Elder's +1/+1
/// for each color read it.
pub fn colors_in_layers(q: &dyn LayerQuery, player: PlayerId) -> ColorSet {
    let state = q.state();
    state.battlefield().iter().filter(|&&id| q.controller(id) == player).fold(ColorSet::NONE, |set, &id| ColorSet(set.0 | q.chars(id).colors.0))
}

/// "Gets +1/+1 for each color among permanents you control" (CR 613.4c, 105.2) as a static ability's effect in the power and
/// toughness layer: the colors, as the layers make them, of the permanents the source's controller controls - each color once
/// however many permanents have it, colorless none, so at most +5/+5. Read again whenever the layers are, so a change in the count
/// applies at once. Faeburrow Elder (itself) and Conqueror's Flail (the equipped creature) print it.
pub fn plus_one_per_color_among_your_permanents(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let colors = colors_in_layers(q, q.controller(source)).iter().count() as i32;
    chars.power = chars.power.map(|power| power + colors);
    chars.toughness = chars.toughness.map(|toughness| toughness + colors);
}

/// "Vivid - This spell costs {1} less to cast for each color among permanents you control" (CR 601.2f): judged once, as the
/// total cost is determined, for the player casting it; generic mana only (CR 118.7a), and colorless is no color. An
/// `own_cost_changes` entry: Rime Chill and Wildvine Pummeler print it.
pub fn cheaper_per_color(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(u32::from(count(q, caster)))
}
