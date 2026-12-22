use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You draw a card and you lose 1 life."
fn draw_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.lose_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Menace (This creature can't be blocked except by two or more creatures.)",
    ],
    abilities: &[
        ability(cost("{2}{B}").and(EXILE_THIS), draw_and_lose_life, "{2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::UNWILLING_INGREDIENT
};
