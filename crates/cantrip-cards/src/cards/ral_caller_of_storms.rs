use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−7: Draw seven cards. Ral deals 7 damage to each creature your opponents control." (CR 121.1, 120.2)
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 7);
    g.end_sentence();
    effects::damage_each_creature_opponents_control(g, item, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::draw_a_card, "+1: Draw a card."),
        ability(loyalty(-2), effects::damage_divided_among_targets, "\u{2212}2: Ral deals 3 damage divided as you choose among one, two, or three targets.")
            .targets(&[targets::ANY.between(1, 3)])
            .divide(Divide { total: 3, reads: None }),
        ability(loyalty(-7), minus_seven, "\u{2212}7: Draw seven cards. Ral deals 7 damage to each creature your opponents control."),
    ],
    ..oracle::RAL_CALLER_OF_STORMS
};
