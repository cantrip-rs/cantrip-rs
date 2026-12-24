use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature or artifact. If you do, draw a card and create a Treasure token." "Another" is any
/// permanent but this one, and covers both the creature and the artifact. Declining is the empty answer to an up-to-one
/// choice, and nobody is asked when nothing is eligible. "If you do": the permanent chosen is sacrificed (CR 701.21a;
/// nothing stops its controller sacrificing it), and only a chosen one draws and makes the Treasure.
fn sacrifice_for_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = select::another_creature_or_artifact_permanents(select::up_to(1));
    if effects::may_sacrifice(g, you, item.object, rule)?.is_empty() {
        return Ok(());
    }
    effects::draw_cards_and_create_treasures::<1, 1>(g, item)
}

/// "Target opponent loses 1 life." (CR 119.3.) A target that is gone loses nothing (CR 608.2b).
fn opponent_loses_a_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        g.lose_life(opponent, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, sacrifice_for_a_card, "When The Sackville-Bagginses enter, you may sacrifice another creature or artifact. If you do, draw a card and create a Treasure token."),
        triggered(triggers::YOU_SACRIFICE_A_TOKEN, opponent_loses_a_life, "Whenever you sacrifice a token, target opponent loses 1 life.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::THE_SACKVILLE_BAGGINSES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
