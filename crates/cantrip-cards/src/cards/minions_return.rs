use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under your control" (CR 603.6c, 110.2a, 400.7e): the card the creature became, if it is
/// still where it went, under the ability's controller whoever owns it. A token has ceased to exist (the ruling, 2020-01-24).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_that_card,
        "When enchanted creature dies, return that card to the battlefield under your control.",
    )],
    ..oracle::MINIONS_RETURN
};
