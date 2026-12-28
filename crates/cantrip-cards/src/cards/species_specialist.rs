use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature of the chosen type dies" (CR 700.4, 603.10a, 607.2d): any player's creature, this one included, that
/// had the chosen type as it last was on the battlefield. With no type chosen there is none.
fn creature_of_the_chosen_type_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && q.state().chosen_subtype(q.linked_to(me)).is_some_and(|chosen| chars.has_subtype(chosen))
    })?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_of_the_chosen_type_dies),
        effects::may_draw_a_card,
        "Whenever a creature of the chosen type dies, you may draw a card.",
    )],
    ..oracle::SPECIES_SPECIALIST
};
