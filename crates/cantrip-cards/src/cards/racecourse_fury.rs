use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Target creature gains haste until end of turn.\"",
    )],
    delayed: &[ability(
        TAP,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{T}: Target creature gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    enchant: Some(targets::LAND),
    ..oracle::RACECOURSE_FURY
};
