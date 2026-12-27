use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, fight, lands, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes the target of a spell" (CR 115.1, 603.2c): each creature you control that becomes a
/// target is its own event, whoever controls the spell; an ability is not a spell, and a creature spell is not yet a creature
/// you control.
fn creature_you_control_targeted_by_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), ability: false, .. }
            if q.is_on_battlefield(*t) && q.controller(*t) == me.controller && q.chars(*t).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<4, { lands::sub(Subtype::Hydra) }>],
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, creature_you_control_targeted_by_a_spell),
        fight::this_fights_first_target,
        "Whenever a creature you control becomes the target of a spell, Gargos fights up to one target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::GARGOS_VICIOUS_WATCHER
};
