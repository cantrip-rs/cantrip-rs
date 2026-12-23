use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            tokens::create_a_white_flying_spirit,
            "When this creature enters, create a 1/1 white Spirit creature token with flying.",
        ),
        ability(
            cost("{1}{B}").and(discard_cards(2)),
            effects::return_this_card_to_battlefield_tapped,
            "{1}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::HAUNTED_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
