use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Malignus's power and toughness are each equal to half the highest life total among your opponents, rounded up" (CR 613.4a,
/// layer 7a): a characteristic-defining ability, asked again whenever characteristics are computed, so it follows the opponents'
/// life totals in every zone. A highest life total below 0 (a player who can't lose the game) makes it
/// negative, since the ability sets power and toughness (CR 107.1b).
fn half_highest_opponent_life(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = state.obj(source).controller;
    let highest = state.opponents(you).map(|p| state.player(p).life).max().unwrap_or(0);
    // Rounded up (CR 107.1a), below 0 too: half of -3 is -1.
    let half = (highest + 1).div_euclid(2);
    chars.power = Some(half);
    chars.toughness = Some(half);
}

/// "Damage that would be dealt by this creature can't be prevented" (CR 615.12): only this creature's damage, combat or not.
fn its_own_damage_cant_be_prevented(_: &dyn Query, asker: &Asker, source: ObjectId, _: Target, _: bool) -> bool {
    source == asker.source
}

pub static CARD: CardDef = CardDef {
    unpreventable_damage: &[its_own_damage_cant_be_prevented],
    statics: &[characteristic_defining(Layer::PtDefine, half_highest_opponent_life, "Malignus's power and toughness are each equal to half the highest life total among your opponents, rounded up.").lost_pt(0, 0)],
    ..oracle::MALIGNUS
};
