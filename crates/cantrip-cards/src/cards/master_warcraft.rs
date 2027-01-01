use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "You choose which creatures attack this turn. You choose which creatures block this turn and how those creatures block" (CR 508.1a,
/// 509.1a, 101.1): each declaration of the turn answers to the same restrictions and requirements, and what each creature attacks is the
/// active player's to choose (the rulings).
fn choose_attacks_and_blocks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::ChoosesAttackers, Duration::EndOfTurn);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::ChoosesBlocks { opponents_only: false }, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], choose_attacks_and_blocks),
    cast_only_if: Some(combat::before_attackers_are_declared),
    ..oracle::MASTER_WARCRAFT
};
