use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, redirection, targets, triggers};
use cantrip_oracle as oracle;

/// Damage "that would be dealt to you and creatures you control" (CR 614.9), read as it would be dealt, so a creature that came later
/// counts; damage to the chosen creature itself stays where it is.
fn to_you_or_your_other_creatures(q: &dyn Query, asker: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    redirection::to_you_or_your_other_permanents(q, asker, chosen, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.target.object().is_none_or(|id| q.chars(id).is(CardType::Creature)))
}

/// "Until end of turn, all damage that would be dealt to you and creatures you control is dealt to the chosen creature instead (if it's
/// still on the battlefield). When that creature dies this turn, ..." (CR 614.9, 603.7c): the target is the chosen creature.
fn sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(chosen) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, chosen, Target::None, Target::Object(chosen));
    g.end_sentence();
    delayed::this_turn_watching(g, item, chosen);
    Ok(())
}

/// "Put its counters on up to one target creature you control and draw a card." (CR 122.8): the counters it had as it died. With no
/// target chosen the card is drawn all the same.
fn pass_on_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_the_subjects_counters_on_target(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], sacrifice),
    granted_replacements: &[redirection::all_damage(
        to_you_or_your_other_creatures,
        "Until end of turn, all damage that would be dealt to you and creatures you control is dealt to the chosen creature instead (if it's still on the battlefield).",
    )],
    delayed: &[triggered(
        triggers::THIS_DIES,
        pass_on_the_counters,
        "When that creature dies this turn, put its counters on up to one target creature you control and draw a card.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL.optional()])],
    ..oracle::HEROIC_SACRIFICE
};
