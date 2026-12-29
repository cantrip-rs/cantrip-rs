use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, exile a creature card from your graveyard" (CR 601.2b, 601.2h).
    additional_cost: Some(exile_from_graveyard_of(1, targets::filters::creature)),
    abilities: &[ability(cost("{3}{U}").and(EXILE_THIS), effects::draw_a_card, "{3}{U}, Exile this card from your graveyard: Draw a card.").from(ZoneKind::Graveyard)],
    ..oracle::COBBLED_LANCER
};
