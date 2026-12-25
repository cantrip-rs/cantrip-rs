use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Create a 1/1 green Squirrel creature token.\"",
    )],
    delayed: &[ability(TAP, tokens::create_a_squirrel, "{T}: Create a 1/1 green Squirrel creature token.")],
    enchant: Some(targets::LAND),
    ..oracle::SQUIRREL_NEST
};
