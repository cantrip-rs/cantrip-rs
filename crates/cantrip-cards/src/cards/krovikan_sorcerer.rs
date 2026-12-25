use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}, Discard a nonblack card: Draw a card." (CR 608.2, 121.1).
fn draw_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    Ok(())
}

/// "{T}, Discard a nonblack card: Draw a card." (CR 608.2).
fn draw_card_2(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    !(q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "{T}, Discard a black card: Draw two cards, then discard one of them." (CR 608.2).
fn draw_two_cards_discard_one_2(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(discard(1, draw_card_2)),
            draw_card,
            "{T}, Discard a nonblack card: Draw a card.",
        ),
        ability(
            TAP.and(discard(1, draw_two_cards_discard_one_2)),
            effects::draw_n_then_discard_one_of_them::<2>,
            "{T}, Discard a black card: Draw two cards, then discard one of them.",
        ),
    ],
    ..oracle::KROVIKAN_SORCERER
};
