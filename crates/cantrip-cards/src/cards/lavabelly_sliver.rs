use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, lands, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to target player or planeswalker and you gain 1 life." (CR 603.6a, 120.3, 119.3).
/// One instruction: the damage and the life are both done by the trigger, and only when its target is still legal.
fn damage_and_gain_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    effects::gain_life(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_ENTERS, damage_and_gain_one_life, "When this creature enters, it deals 1 damage to target player or planeswalker and you gain 1 life.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"When this creature enters, it deals 1 damage to target player or planeswalker and you gain 1 life.\"",
    )],
    ..oracle::LAVABELLY_SLIVER
};
