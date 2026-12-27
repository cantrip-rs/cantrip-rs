use cantrip_api::*;
use cantrip_mechanics::{devoid, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Target opponent exiles the top card of their library" (CR 701.13a): face up, and with an empty library nothing happens.
fn target_opponent_exiles_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0)
        && let Some(&card) = top_of_library(g, player, 1).first()
    {
        g.exile(card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast),
        target_opponent_exiles_the_top_card,
        "Whenever you cast a colorless spell, target opponent exiles the top card of their library.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::THOUGHT_HARVESTER
};
