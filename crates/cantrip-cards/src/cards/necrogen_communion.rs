use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_toxic, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return that card to the battlefield under your control." (CR 603.6c, 110.2a, 400.7e): the card
/// the creature became, if it is still where it went, whoever owns it. A token has ceased to exist.
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_that_card,
        "When enchanted creature dies, return that card to the battlefield under your control.",
    )],
    statics: &[static_ability(Layer::Ability, attached_object, have_toxic::<2>, "Enchanted creature has toxic 2.")],
    ..oracle::NECROGEN_COMMUNION
};
