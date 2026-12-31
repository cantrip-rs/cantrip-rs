use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| tokens::create(g, item.controller, &tokens::SAPROLING, 2).map(drop),
        "When this Aura enters, create two 1/1 green Saproling creature tokens.",
    )],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_trample, "Enchanted creature has trample.")],
    ..oracle::FISTS_OF_IRONWOOD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
