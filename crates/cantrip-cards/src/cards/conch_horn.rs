use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(SACRIFICE_THIS).and(TAP),
            effects::draw_two_then_put_a_card_on_top,
            "{1}, {T}, Sacrifice this artifact: Draw two cards, then put a card from your hand on top of your library.",
        ),
    ],
    ..oracle::CONCH_HORN
};
