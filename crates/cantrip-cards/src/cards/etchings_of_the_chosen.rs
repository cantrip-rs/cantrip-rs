use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_you_control_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "A creature of the chosen type" as a sacrificed cost (CR 701.21a, 607.2d): a creature, as the layers made it, of the type
/// chosen for this ability's text. With no type chosen none is one.
fn creature_of_the_chosen_type(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.state()
        .chosen_subtype(q.linked_to(asker))
        .is_some_and(|chosen| q.chars(id).is(CardType::Creature) && q.chars(id).has_subtype(chosen))
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(
        Layer::PtModify,
        creatures_you_control_of_chosen_type,
        statics::plus_pt::<1, 1>,
        "Creatures you control of the chosen type get +1/+1.",
    )],
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, creature_of_the_chosen_type)),
        effects::target_creature_gains_indestructible,
        "{1}, Sacrifice a creature of the chosen type: Target creature you control gains indestructible until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::ETCHINGS_OF_THE_CHOSEN
};
