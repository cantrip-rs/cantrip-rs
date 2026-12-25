use cantrip_api::*;
use cantrip_mechanics::{champion, lands, statics, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::AN_ELF,
        champion::WHEN_THIS_LEAVES,
        ability(cost("{2}{G}"), tokens::create_a_wolf, "{2}{G}: Create a 2/2 green Wolf creature token."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Wolf) }>,
        statics::have_deathtouch,
        "Wolves you control have deathtouch.",
    )],
    ..oracle::WRENS_RUN_PACKMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
