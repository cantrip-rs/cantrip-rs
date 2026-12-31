use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{creature_cards_in_graveyard, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, create a 2/2 green Wolf creature token that's tapped and attacking for each creature card in
/// your graveyard." (CR 508.4, 603.2): the creature cards are counted as the trigger resolves, and the Wolves enter attacking the
/// player or planeswalker their controller chooses, asked only when there is a choice. With no creature card there are none.
fn wolf_tapped_and_attacking_for_each_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creature_cards_in_graveyard(g, item.controller);
    let wolf = g.card_id(&tokens::WOLF);
    create_attacking_of_your_choice(g, item.controller, item.object, wolf, count, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        wolf_tapped_and_attacking_for_each_creature_card,
        "Whenever this creature attacks, create a 2/2 green Wolf creature token that's tapped and attacking for each creature card in your graveyard.",
    )],
    ..oracle::KESSIG_CAGEBREAKERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
