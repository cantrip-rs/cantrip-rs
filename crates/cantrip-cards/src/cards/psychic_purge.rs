use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Psychic Purge deals 1 damage to any target" (CR 120.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    abilities: &[triggered(
        triggers::AN_OPPONENT_MAKES_YOU_DISCARD_THIS,
        effects::that_player_loses_life::<5>,
        "When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life.",
    )
    .functions_in(WHERE_A_DISCARD_ENDS)],
    ..oracle::PSYCHIC_PURGE
};
