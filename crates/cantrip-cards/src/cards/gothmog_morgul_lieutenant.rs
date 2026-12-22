use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, amass_orcs::<1>, "When Gothmog enters, amass Orcs 1.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creature_tokens,
        statics::have_deathtouch,
        "Creature tokens you control have deathtouch.",
    )],
    ..oracle::GOTHMOG_MORGUL_LIEUTENANT
};
