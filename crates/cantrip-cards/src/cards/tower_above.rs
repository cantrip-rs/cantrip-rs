use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +4/+4 and gains trample, wither, and '[the ability below]'" (CR 611.2a, 613.1f): one
/// instruction. The creature has the ability itself, so its controller controls the trigger and chooses the target (CR 603.3a).
fn tower(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let must_block = AbilityRef::delayed(g.card_id(&CARD), 0);
    g.one_instruction(&mut |g| {
        pump(g, item.object, creature, 4, 4);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample, Keyword::Wither])), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::AddAbility(must_block), Duration::EndOfTurn);
        Ok(())
    })
}

/// "Target creature blocks it this turn if able." (CR 509.1c): a requirement, obeyed as far as the restrictions allow; "it" is the
/// creature with the ability.
fn target_creature_blocks_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(blocker) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, blocker, EffectKind::MustBlockAttacker(item.object), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tower),
    delayed: &[triggered(THIS_ATTACKS, target_creature_blocks_it, "When this creature attacks, target creature blocks it this turn if able.")
        .targets(&[targets::CREATURE])],
    ..oracle::TOWER_ABOVE
};
