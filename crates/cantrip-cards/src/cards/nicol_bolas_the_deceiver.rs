use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, players, targets};
use cantrip_oracle as oracle;

/// "+3: Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card." (CR 101.4,
/// 118.12a): each opponent chooses in turn order, and may always choose the life loss; then it all happens at once (the rulings).
fn plus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    players::each_opponent_loses_life_unless_sacrifices_or_discards(g, item, &CARD, targets::filters::nonland, 1, 3)
}

/// "−3: Destroy target creature. Draw a card.": the card is drawn if the creature was not destroyed too (the ruling).
fn minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

/// "−11: Nicol Bolas deals 7 damage to each opponent. You draw seven cards." (CR 120.3, 121.1): state-based actions wait until
/// both are done (the ruling).
fn minus_eleven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 7);
    g.end_sentence();
    g.draw(item.controller, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Sacrifice a nonland permanent", "Discard a card", "Lose 3 life"],
    abilities: &[
        ability(loyalty(3), plus_three, "+3: Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card."),
        ability(loyalty(-3), minus_three, "\u{2212}3: Destroy target creature. Draw a card.").targets(&[targets::CREATURE]),
        ability(loyalty(-11), minus_eleven, "\u{2212}11: Nicol Bolas deals 7 damage to each opponent. You draw seven cards."),
    ],
    ..oracle::NICOL_BOLAS_THE_DECEIVER
};
