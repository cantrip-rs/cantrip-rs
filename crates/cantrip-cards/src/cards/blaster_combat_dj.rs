use cantrip_api::*;
use cantrip_mechanics::{convert, effects, haste_until_end_of_turn, modular, more_than_meets_the_eye, replacements, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Other nontoken artifact creatures and Vehicles you control": either kind, no token and never Blaster itself. "Nontoken" goes with both.
fn nontoken_artifact_creature_or_vehicle(token: bool, chars: &Chars, vehicle: Subtype) -> bool {
    !token && ((chars.is(CardType::Artifact) && chars.is(CardType::Creature)) || chars.has_subtype(vehicle))
}

/// Those that have modular 1 from Blaster (CR 613.1f), judged after the type-changing effects.
fn have_modular(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let vehicle = q.words(source).subtype(Subtype::Vehicle);
    affected != source && q.controller(affected) == q.controller(source) && nontoken_artifact_creature_or_vehicle(q.state().obj(affected).token, so_far, vehicle)
}

/// "They enter with an additional +1/+1 counter on them" (CR 614.1c, 614.12, 702.43a): one that will have modular 1 as it exists on the
/// battlefield, entering while Blaster is there already.
fn one_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let vehicle = q.words(asker.source).subtype(Subtype::Vehicle);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && nontoken_artifact_creature_or_vehicle(q.obj(z.object).token, &q.chars(z.object), vehicle))
}

fn another_artifact(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && targets::filters::another_artifact(q, asker, id))
}

/// "Move X +1/+1 counters from Blaster onto another target artifact. That artifact gains haste until end of turn. If Blaster has no +1/+1
/// counters on it, convert it" (CR 122.5, 608.2c): with fewer than X, all of them move.
fn move_counters_and_give_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let on_blaster = |g: &dyn Game| if g.is_on_battlefield(item.object) { g.obj(item.object).counters(CounterKind::PlusOne) } else { 0 };
    let moved = on_blaster(g).min(i32::try_from(item.x).unwrap_or(i32::MAX));
    g.move_counters(item.object, artifact, CounterKind::PlusOne, moved);
    haste_until_end_of_turn(g, item.object, artifact);
    if on_blaster(g) == 0 { convert::convert_self(g, item) } else { Ok(()) }
}

pub static BACK: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[
        modular::TRIGGER,
        ability(
            cost("{X}, {T}"),
            move_counters_and_give_haste,
            "{X}, {T}: Move X +1/+1 counters from Blaster onto another target artifact. That artifact gains haste until end of turn. If Blaster has no +1/+1 counters on it, convert it. Activate only as a sorcery.",
        )
        .targets(&[target(another_artifact)])
        .sorcery_speed(),
    ],
    ..oracle::BLASTER_MORALE_BOOSTER
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{1}{R}{G}"), "More Than Meets the Eye {1}{R}{G} (You may cast this card converted for {1}{R}{G}.)")],
    statics: &[static_ability(
        Layer::Ability,
        have_modular,
        statics::grant_delayed_ability,
        "Other nontoken artifact creatures and Vehicles you control have modular 1. (They enter with an additional +1/+1 counter on them. When they die, you may put their +1/+1 counters on target artifact creature.)",
    )],
    delayed: &[modular::TRIGGER],
    replacements: &[replacement(ReplacementKind::ZoneChange, one_enters_under_you, replacements::enters_with_an_additional_plus_one_counter, "modular 1: puts an additional +1/+1 counter on it")],
    abilities: &[triggered(triggers::YOU_PUT_PLUS_ONE_COUNTERS_ON_THIS, convert::convert_self, "Whenever you put one or more +1/+1 counters on Blaster, convert it.")],
    back: Some(&BACK),
    ..oracle::BLASTER_COMBAT_DJ
};
