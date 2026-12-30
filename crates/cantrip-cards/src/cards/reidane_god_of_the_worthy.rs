use cantrip_api::*;
use cantrip_mechanics::{prevention, redirection, replacements, triggers};
use cantrip_oracle as oracle;

/// "Noncreature spells your opponents cast with mana value 4 or greater cost {2} more to cast." (CR 601.2f): the spell as it is on the
/// stack while it is being cast, the value chosen for X in its mana value (CR 202.3e, the ruling).
fn tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player != q.controller(source) && !q.chars(spell).is(CardType::Creature) && q.mana_value(spell) >= 4 => CostDelta::more(2),
        _ => CostDelta::NONE,
    }
}

/// "Snow lands your opponents control enter tapped" (CR 614.1d): the land as it would exist on the battlefield (CR 614.12), under the
/// player it enters under (CR 110.2a).
fn an_opponents_snow_land_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    let c = q.chars(z.object);
    z.to.is(ZoneKind::Battlefield) && !z.tapped && z.controller != asker.controller && c.is(CardType::Land) && c.supertypes.snow
}

/// "If a source an opponent controls would deal damage to you or a permanent you control" (CR 615.1): each source's damage to each of
/// them is its own (the ruling).
fn an_opponents_source_to_you_or_yours(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    q.controller(d.source) != asker.controller && redirection::to_you_or_a_permanent_you_control(q, asker, d)
}

/// "Whenever you or another permanent you control becomes the target of a spell or ability an opponent controls" (CR 603.2c): not this one.
fn you_or_another_permanent_targeted_by_an_opponent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if matches!(event, Event::BecameTarget { target, .. } if *target == Target::Object(source)) {
        return None;
    }
    triggers::you_or_your_permanent_targeted_by_an_opponent(q, source, event)
}

pub static BACK: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents 1 of that damage",
        applies: an_opponents_source_to_you_or_yours,
        amount: PreventionAmount::Specific(prevention::prevent_this_many::<1>),
        then: None,
    }],
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, you_or_another_permanent_targeted_by_an_opponent),
        triggers::counter_that_spell_or_ability_unless_its_controller_pays::<1>,
        "Whenever you or another permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.",
    )],
    ..oracle::VALKMIRA_PROTECTORS_SHIELD
};

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::ZoneChange, an_opponents_snow_land_enters, replacements::opponents_enter_tapped_apply, "enters tapped")],
    cost_changes: &[tax],
    back: Some(&BACK),
    ..oracle::REIDANE_GOD_OF_THE_WORTHY
};
