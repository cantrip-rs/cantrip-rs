use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Target creature can't block this turn.\"",
    )],
    delayed: &[ability(TAP, effects::first_target_cant_block_this_turn, "{T}: Target creature can't block this turn.")
        .targets(&[targets::CREATURE])],
    enchant: Some(targets::LAND),
    ..oracle::HOSTILE_REALM
};
