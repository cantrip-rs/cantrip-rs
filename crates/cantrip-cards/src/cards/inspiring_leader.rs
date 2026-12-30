use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// The ability is each commander's own, so "you" in it is the commander's controller (CR 113.8), and two commander creatures
/// each have it (the 2022-06-10 ruling).
pub static CARD: CardDef = CardDef {
    delayed: &[granted_static_ability(Layer::PtModify, statics::your_creature_tokens, statics::plus_pt::<2, 2>, "Creature tokens you control get +2/+2.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Creature tokens you control get +2/+2.\"",
    )],
    ..oracle::INSPIRING_LEADER
};
