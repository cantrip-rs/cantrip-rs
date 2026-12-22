use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain hexproof until your next turn. You gain 2 life." The hexproof is the caster's, until the start of their next turn
/// (CR 702.11, 119.3, 611.2a).
fn hexproof_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::PlayerHexproof, Duration::UntilNextTurnOf(item.controller));
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], hexproof_and_gain_two), rebound: true, ..oracle::BLOSSOMING_CALM };
