use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "They lose 2 life and you gain 2 life" (CR 119.3): the subject player loses, the Aura's controller gains.
fn subject_loses_2_you_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.lose_life(player, 2);
    }
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_DRAWS_A_CARD,
        subject_loses_2_you_gain_2,
        "Whenever enchanted player draws a card, they lose 2 life and you gain 2 life.",
    )],
    enchant: Some(targets::PLAYER),
    madness: Some(mana("{3}{B}")),
    ..oracle::CURSE_OF_FOOLS_WISDOM
};
