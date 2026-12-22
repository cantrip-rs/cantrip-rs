use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "The next time it would deal combat damage this turn" is a replacement effect about this creature (CR 614.9), and "you" is
/// the player who lost the flip (CR 109.5).
fn flip_for_its_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
        g.add_effect(item.object, item.object, kind, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS_OR_BLOCKS, flip_for_its_damage,
        "Whenever this creature attacks or blocks, flip a coin. If you lose the flip, the next time it would deal combat damage this turn, it deals that damage to you instead.")],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, replacements::combat_damage_dealt_by_it, replacements::damage_dealt_to_you_instead,
        "it deals that damage to you instead")
        .once()
        .text("If you lose the flip, the next time it would deal combat damage this turn, it deals that damage to you instead.")],
    ..oracle::GOBLIN_PSYCHOPATH
};
