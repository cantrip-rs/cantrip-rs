use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{dying, Which}};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with toughness 4 or greater dies" (CR 700.4, 603.10a): a creature you control, this one
/// included, that last had toughness 4 or greater on the battlefield. The controller is read as it was before the death.
fn creature_you_control_with_toughness_four_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = dying(q, source, Which::A, event, |q, id| q.chars(id).is(CardType::Creature) && q.chars(id).toughness.is_some_and(|t| t >= 4))?;
    if q.controller(old) == q.controller(source) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, creature_you_control_with_toughness_four_dies),
        effects::gain_life_amount::<4>,
        "Whenever a creature you control with toughness 4 or greater dies, you gain 4 life.",
    )],
    ..oracle::SULTAI_FLAYER
};
