use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{U/R}").and(EXILE_THIS),
        effects::draw_then_discard::<2, 1>,
        "{4}{U/R}, Exile this card from your graveyard: Draw two cards, then discard a card.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::MAESTROS_INITIATE
};
