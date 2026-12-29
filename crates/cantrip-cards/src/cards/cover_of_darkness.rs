use cantrip_api::*;
use cantrip_mechanics::{chosen_type::enters_choosing_a_creature_type, statics};
use cantrip_oracle as oracle;

/// "Creatures of the chosen type": any player's creature that is the type chosen as this entered (CR 205.3m, 613.1f), judged on
/// what the earlier layers made it.
fn creatures_of_the_chosen_type(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    q.state().chosen_subtype(q.linked_to(source)).is_some_and(|t| so_far.is(CardType::Creature) && so_far.has_subtype(t))
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(
        Layer::Ability,
        creatures_of_the_chosen_type,
        statics::have_fear,
        "Creatures of the chosen type have fear. (They can't be blocked except by artifact creatures and/or black creatures.)",
    )],
    ..oracle::COVER_OF_DARKNESS
};
