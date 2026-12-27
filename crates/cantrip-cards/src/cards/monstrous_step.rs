use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets +7/+7 until end of turn. Up to one other target creature blocks it this turn if able." (CR 509.1c, 611.2a): the
/// second creature must block the first if it can, until the turn ends. Nothing of the blocking happens if the first target is no longer
/// legal as the spell resolves (CR 608.2b). Cycling is CR 702.29a.
fn pump_and_must_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<7, 7>(g, item)?;
    g.end_sentence();
    if let (Some(attacker), Some(blocker)) = (targets::object(g, item, 0), targets::object(g, item, 1)) {
        g.add_effect(item.object, blocker, EffectKind::MustBlockAttacker(attacker), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.optional()], pump_and_must_block),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::MONSTROUS_STEP
};
