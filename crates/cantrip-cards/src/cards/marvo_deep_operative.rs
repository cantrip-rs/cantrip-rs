use cantrip_api::*;
use cantrip_mechanics::{choose, clash, triggers};
use cantrip_oracle as oracle;

/// "Clash with defending player" (CR 701.30, 508.5): the player Marvo attacks, or the controller of the planeswalker or the
/// protector of the battle it attacks, still so once Marvo has left combat.
fn clash_with_the_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(defending) = g.defending_player(item.object) {
        clash::with(g, item, defending)?;
    }
    Ok(())
}

/// "Draw a card. Then you may cast a spell from your hand with mana value 8 or less without paying its mana cost." (CR 121.1,
/// 608.2g, 118.9): the card drawn may be the one cast. The mana value is the spell's as it would be cast, an X being 0 (CR 107.3b).
fn draw_then_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 8)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, clash_with_the_defender, "Whenever Marvo attacks, clash with defending player."),
        triggered(
            clash::YOU_WIN_A_CLASH,
            draw_then_cast,
            "Whenever you win a clash, draw a card. Then you may cast a spell from your hand with mana value 8 or less without paying its mana cost.",
        ),
    ],
    ..oracle::MARVO_DEEP_OPERATIVE
};
