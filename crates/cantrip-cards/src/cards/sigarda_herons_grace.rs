use cantrip_api::*;
use cantrip_mechanics::statics::{have_hexproof, your_of_subtype, YOU_HAVE_HEXPROOF};
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    player_keywords: &[YOU_HAVE_HEXPROOF],
    statics: &[static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Human) }>,
        have_hexproof,
        "You and Humans you control have hexproof.",
    )],
    abilities: &[ability(
        cost("{2}").and(exile_from_graveyard(1)),
        tokens::create_human_soldiers::<1>,
        "{2}, Exile a card from your graveyard: Create a 1/1 white Human Soldier creature token.",
    )],
    ..oracle::SIGARDA_HERONS_GRACE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
