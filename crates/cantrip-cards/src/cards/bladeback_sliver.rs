use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Hellbent — As long as you have no cards in hand, Sliver creatures you control have "{T}: This creature deals 1 damage to
/// target player or planeswalker."" (CR 613.1f, 113.6): the Sliver creatures you control, judged on the cards in its controller's
/// hand as the layers are applied (the same test Case of the Crimson Pulse's "no cards in hand" makes).
fn hellbent_sliver_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>(q, source, affected, so_far)
        && q.state().zone(Zone::hand(q.state().obj(source).controller)).is_empty()
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    statics: &[static_ability(
        Layer::Ability,
        hellbent_sliver_creatures_you_control,
        statics::grant_delayed_ability,
        "Hellbent \u{2014} As long as you have no cards in hand, Sliver creatures you control have \"{T}: This creature deals 1 damage to target player or planeswalker.\"",
    )],
    ..oracle::BLADEBACK_SLIVER
};
