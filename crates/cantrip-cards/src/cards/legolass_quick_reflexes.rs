use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_BECOMES_TAPPED;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The granted "Whenever this creature becomes tapped" trigger is the card's delayed ability 0 (CR 611.2a, 613.1f): the creature gets it
/// as a continuous effect of the spell until the end of the turn, and it is the creature's ability, so "it" is the creature.
const TAPPED_TRIGGER: u8 = 0;

/// "Untap target creature. Until end of turn, it gains reach, hexproof, and "Whenever this creature becomes tapped, it deals damage
/// equal to its power to up to one target creature."" (CR 701.26b, 611.2a, 613.1f, 702.17, 702.11): the untap, then one instruction
/// of continuous effects on the creature, which are the spell's; nothing happens if the target is no longer legal (CR 608.2b).
/// Split second (CR 702.61a).
fn quick_reflexes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(creature);
    g.end_sentence();
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Reach);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Hexproof);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, TAPPED_TRIGGER)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::CREATURE], quick_reflexes),
    delayed: &[triggered(
        THIS_BECOMES_TAPPED,
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "Whenever this creature becomes tapped, it deals damage equal to its power to up to one target creature.",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::LEGOLASS_QUICK_REFLEXES
};
