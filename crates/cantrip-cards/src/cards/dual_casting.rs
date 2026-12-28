use cantrip_api::*;
use cantrip_mechanics::{attach, copy, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has \"{R}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.\""
/// (CR 303.4, 613.1f): the aura attaches to the creature and gives it an activated ability in layer 6 (CR 613.1f). Its {R} and {T}
/// are the activation cost (CR 602.1a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"{R}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.\"",
    )],
    delayed: &[ability(
        cost("{R}").and(TAP),
        copy::copy_target_spell,
        "{R}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL])],
    ..oracle::DUAL_CASTING
};
