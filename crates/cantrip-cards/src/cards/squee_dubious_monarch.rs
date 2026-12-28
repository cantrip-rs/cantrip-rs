use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 red Goblin creature token that's tapped and attacking" (CR 508.4): its controller chooses the player or
/// planeswalker it attacks, not necessarily Squee's. It was never declared as an attacker.
fn goblin_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.card_id(&tokens::GOBLIN);
    create_attacking_of_your_choice(g, item.controller, item.object, goblin, 1, true)?;
    Ok(())
}

const FROM_GRAVEYARD: &str =
    "You may cast this card from your graveyard by paying {3}{R} and exiling four other cards from your graveyard rather than paying its mana cost.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        goblin_tapped_and_attacking,
        "Whenever Squee attacks, create a 1/1 red Goblin creature token that's tapped and attacking.",
    )],
    // An alternative cost (CR 118.9) of a permission to cast it from the graveyard (CR 601.3): the four cards are others,
    // and no timing rule changes.
    ways: &[way(Cost { mana: mana("{3}{R}"), ..exile_from_graveyard(4) }, ZoneKind::Graveyard, FROM_GRAVEYARD)],
    ..oracle::SQUEE_DUBIOUS_MONARCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
