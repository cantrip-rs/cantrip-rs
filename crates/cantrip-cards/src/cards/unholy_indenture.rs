use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under your control with a +1/+1 counter on it." (CR 603.6c, 110.2a, 400.7e, 122.6):
/// the card the creature became, if it is still where it went, under the Aura's controller whoever owns it. A token is not
/// returned (the ruling).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[(CounterKind::PlusOne, 1)])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_that_card,
        "When enchanted creature dies, return that card to the battlefield under your control with a +1/+1 counter on it.",
    )],
    ..oracle::UNHOLY_INDENTURE
};
