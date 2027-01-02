use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, return that card to the battlefield under your control" (CR 110.2a, 603.10a): the card the creature
/// became in the graveyard, each card of a merged permanent together (CR 731.3c), enters under the Aura's controller, whoever owns it.
fn return_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(
            cantrip_mechanics::triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
            return_under_your_control,
            "When enchanted creature dies, return that card to the battlefield under your control.",
        ),
        triggered(THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    ..oracle::FOOLS_DEMISE
};
