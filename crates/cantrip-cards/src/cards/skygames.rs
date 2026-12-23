use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Target creature gains flying until end of turn. Activate only as a sorcery.\"",
    )],
    delayed: &[ability(
        TAP,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
        "{T}: Target creature gains flying until end of turn. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE])
    .sorcery_speed()],
    enchant: Some(targets::LAND),
    ..oracle::SKYGAMES
};
