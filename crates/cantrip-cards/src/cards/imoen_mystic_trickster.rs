use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;
use super::undercity::CARD as UNDERCITY;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Draw a card. Draw another card if you've completed a dungeon" (CR 309.7): the count is read as the ability resolves.
fn draw_cards_at_your_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if history::completed_a_dungeon(g, item.controller) { 2 } else { 1 };
    g.draw(item.controller, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            triggers::YOUR_END_STEP,
            draw_cards_at_your_end_step,
            "At the beginning of your end step, if you have the initiative, draw a card. Draw another card if you've completed a dungeon.",
        )
        .condition(effects::you_have_the_initiative),
    ],
    ..oracle::IMOEN_MYSTIC_TRICKSTER
};

/// The Undercity dungeon that taking the initiative ventures into: the gate build needs it in the card table.
pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
