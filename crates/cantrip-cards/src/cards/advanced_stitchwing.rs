use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(discard_cards(2)),
        effects::return_this_card_to_battlefield_tapped,
        "{2}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::ADVANCED_STITCHWING
};
