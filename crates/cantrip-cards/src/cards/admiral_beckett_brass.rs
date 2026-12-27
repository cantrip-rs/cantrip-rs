use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "A player who was dealt combat damage by three or more Pirates this turn" (CR 120.3, 510.2): three different sources, each a
/// Pirate as it dealt its damage, whatever has become of it and whoever controlled it (the rulings).
fn dealt_combat_damage_by_three_pirates(q: &dyn Query, source: ObjectId, player: PlayerId) -> bool {
    let pirate = q.words(source).subtype(Subtype::Pirate);
    let mut pirates: Vec<ObjectId> = Vec::new();
    for d in q.history().damage_dealt() {
        if d.combat && d.target == Target::Player(player) && !pirates.contains(&d.source) && d.chars(q).has_subtype(pirate) {
            pirates.push(d.source);
        }
    }
    pirates.len() >= 3
}

/// "Target nonland permanent controlled by a player who was dealt combat damage by three or more Pirates this turn" (CR 115.1).
fn plunder(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id)
        && !q.chars(id).is(CardType::Land)
        && dealt_combat_damage_by_three_pirates(q, asker.source, q.controller(id)))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Pirate) }>,
        statics::plus_pt::<1, 1>,
        "Other Pirates you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::gain_control_of_target,
        "At the beginning of your end step, gain control of target nonland permanent controlled by a player who was dealt combat damage by three or more Pirates this turn.",
    )
    .targets(&[target(plunder)])],
    ..oracle::ADMIRAL_BECKETT_BRASS
};
