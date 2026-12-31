use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Dinosaur you control with flying enters" (CR 603.6a, 702.9): this creature itself, whatever it
/// is as it enters, or another creature you control that is a Dinosaur and has flying as it enters.
fn this_or_another_dinosaur_with_flying_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if triggers::this_enters(q, me.source, event).is_some() {
        return Fired::PLAIN;
    }
    triggers::another_creature_you_control_with_flying_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    if q.chars(*new).has_subtype(q.words(me.source).subtype(Subtype::Dinosaur)) { Fired::PLAIN } else { None }
}

/// "Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains flying and haste until end
/// of turn." (CR 611.2a, 613.1b, 613.1f, 702.9, 702.10): the creature is the one whose control changed, so the delayed ability below
/// is about it. Nothing is set up if the target is no longer legal (CR 608.2b).
fn gain_control_untap_and_give_flying_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::gain_control_and_untap(g, item, Duration::EndOfTurn) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying, Keyword::Haste])), Duration::EndOfTurn);
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

/// "At the beginning of the next end step, target land deals 3 damage to that creature" (CR 603.7, 120.3): the land is the target
/// chosen as this triggers, and the creature is the delayed ability's subject. Nothing happens if either has left (CR 400.7).
fn land_deals_three_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(land), Some(creature)) = (targets::object(g, item, 0), item.subject.object()) else { return Ok(()) };
    g.damage(land, Target::Object(creature), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_dinosaur_with_flying_enters),
        gain_control_untap_and_give_flying_and_haste,
        "Whenever this creature or another Dinosaur you control with flying enters, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains flying and haste until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    delayed: &[delayed_trigger(
        land_deals_three_to_that_creature,
        "At the beginning of the next end step, target land deals 3 damage to that creature.",
    )
    .targets(&[targets::LAND])],
    ..oracle::SWOOPING_PTERANODON
};
