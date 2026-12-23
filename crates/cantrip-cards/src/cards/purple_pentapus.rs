use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::surveil(g, item, 1), "When this creature enters, surveil 1."),
        ability(
            cost("{2}{B}").and(TAP_AN_UNTAPPED_CREATURE),
            effects::return_this_card_to_battlefield_tapped,
            "{2}{B}, Tap an untapped creature you control: Return this card from your graveyard to the battlefield tapped.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::PURPLE_PENTAPUS
};
