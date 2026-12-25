use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +1/+1 for each creature you control and gains trample. It must be blocked this turn if able."
/// (CR 611.2a, 608.2h, 702.19, 509.1c): X is counted once as the spell resolves, the target included, and the +X/+X, the trample and the
/// requirement last until end of turn; nothing if the target is no longer legal (CR 608.2b), and then the requirement is not added.
fn pump_by_creatures_you_control_trample_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        effects::target_creature_gets_plus_x_x_for_creatures_you_control(g, item)?;
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), Duration::EndOfTurn);
        Ok(())
    })?;
    g.end_sentence();
    combat::target_creature_must_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_by_creatures_you_control_trample_and_must_be_blocked),
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::KING_HARALDS_REVENGE
};
