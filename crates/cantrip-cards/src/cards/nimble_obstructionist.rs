use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, triggers};
use cantrip_oracle as oracle;

/// "Target activated or triggered ability you don't control" (CR 115.1, 109.5): an ability on the stack whose controller is not the
/// asker. A mana ability is never on the stack to be targeted (CR 605.3b), and a spell is not an ability.
fn ability_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| i.kind != StackKind::Spell && i.serial == serial && i.controller != asker.controller)
}

/// "When you cycle this card, counter target activated or triggered ability you don't control." (CR 701.6, 702.29c): the ability is
/// countered as this resolves if it is still on the stack (CR 608.2b).
fn counter_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

/// Flash and flying are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, counter_it,
            "When you cycle this card, counter target activated or triggered ability you don't control.")
            .targets(&[target(ability_you_dont_control)]),
    ],
    ..oracle::NIMBLE_OBSTRUCTIONIST
};
