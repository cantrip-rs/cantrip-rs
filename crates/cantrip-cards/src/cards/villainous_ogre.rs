use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    // Listed in `delayed` because the creature only has it while the static ability gives it (CR 604.1, 613.1f).
    delayed: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_you_control_a::<{ lands::sub(Subtype::Demon) }>,
        statics::grant_delayed_ability,
        "As long as you control a Demon, this creature has \"{B}: Regenerate this creature.\"",
    )],
    ..oracle::VILLAINOUS_OGRE
};
