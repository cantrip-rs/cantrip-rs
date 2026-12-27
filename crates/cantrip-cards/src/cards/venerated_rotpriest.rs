use cantrip_api::*;
use cantrip_mechanics::{poison, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes the target of a spell" (CR 115.1, 603.2c): a spell, not an ability, whoever casts it,
/// and a creature on the battlefield; each such creature that becomes a target is its own event.
fn creature_you_control_becomes_target_of_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), ability: false, .. }
            if q.is_on_battlefield(*t) && q.controller(*t) == me.controller && q.chars(*t).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, creature_you_control_becomes_target_of_a_spell),
        poison::target_player_gets::<1>,
        "Whenever a creature you control becomes the target of a spell, target opponent gets a poison counter.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::VENERATED_ROTPRIEST
};
