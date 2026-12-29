//! Domain (an ability word, CR 207.2c): count the basic land types among lands a player controls (CR 305.6).
//! Fblthp, Knows the Way, Territorial Kavu and Leyline Binding use this same count.

use cantrip_api::*;

/// The number of distinct basic land types among lands `player` controls, using current characteristics.
pub fn count(q: &dyn Query, player: PlayerId) -> u8 {
    count_types(q.state(), player, |id| q.chars(id))
}

/// The same count during a continuous effect, using the characteristics from the preceding layers.
pub fn count_in_layers(q: &dyn LayerQuery, player: PlayerId) -> u8 {
    count_types(q.state(), player, |id| q.chars(id))
}

fn count_types(state: &GameState, player: PlayerId, chars: impl Fn(ObjectId) -> Chars) -> u8 {
    let mut types = SubtypeSet::NONE;
    for &id in state.battlefield() {
        if state.obj(id).controller != player {
            continue;
        }
        let land = chars(id);
        if land.is(CardType::Land) {
            for kind in land.subtypes.iter().filter(|kind| kind.basic_mana().is_some()) {
                types = types.with(kind);
            }
        }
    }
    types.iter().count() as u8
}

/// "Domain \u{2014} [affected] gets +`P`/+`T` for each basic land type among lands you control" (CR 613.4c, layer 7c), as the `apply` of a
/// `Layer::PtModify` static: the count is made for the source's controller as the layers are asked, so it follows the lands as they change.
/// Kavu Scout, Wayfaring Giant, Strength of Unity and Exotic Curse print it (the affected object is the source or the attached creature).
pub fn plus_pt_per_type<const P: i32, const T: i32>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = count_in_layers(q, q.state().obj(source).controller) as i32;
    chars.power = chars.power.map(|v| v + P * n);
    chars.toughness = chars.toughness.map(|v| v + T * n);
}

/// "Target creature gets +`P`/+`T` until end of turn for each basic land type among lands you control" (CR 608.2h, 611.2a): the count is made
/// once as the spell or ability resolves, for its controller; nothing if the target is no longer legal (CR 608.2b). Gaea's Might, Might of
/// Alara, Drag Down, Power Armor and Radha, Coalition Warlord print it.
pub fn target_creature_gets_per_type<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = count(g, item.controller) as i32;
    if let Some(creature) = crate::targets::object(g, item, 0) {
        crate::pump(g, item.object, creature, P * n, T * n);
    }
    Ok(())
}

/// "Domain \u{2014} This spell costs {`N`} less to cast for each basic land type among lands you control" (CR 601.2f, 118.7a), an entry
/// of `own_cost_changes`: counted for the player casting it as the cost is determined, off its generic mana only. Stratadon and
/// Yavimaya Sojourner ({1}), Draco and Scion of Draco ({2}) print it.
pub fn less_per_type<const N: u32>(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(N * u32::from(count(q, player)))
}
