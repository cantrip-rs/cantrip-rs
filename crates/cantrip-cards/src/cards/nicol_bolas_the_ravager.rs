use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, exile_and_return_transformed, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile Nicol Bolas, then return him to the battlefield transformed under his owner's control" (CR 712.11a): nothing if he has
/// left the battlefield already (the ruling, CR 400.7).
fn transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    exile_and_return_transformed(g, item.object, owner)
}

// --- Nicol Bolas, the Arisen ---------------------------------------------------------------------------------------

fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    Ok(())
}

fn minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 10);
    Ok(())
}

/// "Target creature or planeswalker card from a graveyard" (CR 115.1): any player's.
fn creature_or_planeswalker_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature, CardType::Planeswalker])
}

/// "−4: Put target creature or planeswalker card from a graveyard onto the battlefield under your control." (CR 110.2a)
fn minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    Ok(())
}

/// "−12: Exile all but the bottom card of target player's library." (CR 406.2)
fn minus_twelve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let mut cards = g.state().zone(Zone::library(player)).to_vec();
    cards.pop();
    g.exile_all(&cards);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), plus_two, "+2: Draw two cards."),
        ability(loyalty(-3), minus_three, "\u{2212}3: Nicol Bolas deals 10 damage to target creature or planeswalker.").targets(&[targets::CREATURE_OR_PLANESWALKER]),
        ability(loyalty(-4), minus_four, "\u{2212}4: Put target creature or planeswalker card from a graveyard onto the battlefield under your control.")
            .targets(&[target(creature_or_planeswalker_card)]),
        ability(loyalty(-12), minus_twelve, "\u{2212}12: Exile all but the bottom card of target player's library.").targets(&[targets::PLAYER]),
    ],
    ..oracle::NICOL_BOLAS_THE_ARISEN
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::each_opponent_discards_a_card, "When Nicol Bolas enters, each opponent discards a card."),
        ability(
            cost("{4}{U}{B}{R}"),
            transform,
            "{4}{U}{B}{R}: Exile Nicol Bolas, then return him to the battlefield transformed under his owner's control. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::NICOL_BOLAS_THE_RAVAGER
};
