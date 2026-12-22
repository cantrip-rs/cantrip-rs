use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "That creature's controller loses 1 life" (CR 608.2h): the creature that attacked, whoever controls it as the ability resolves,
/// its last controller if it has left the battlefield since the attack.
fn that_creatures_controller_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let controller = g.controller(creature);
        g.lose_life(controller, 1);
    }
    Ok(())
}

/// "When this enchantment enters, you become the monarch." (CR 726.1) and "Whenever a creature attacks you or a planeswalker you
/// control, that creature's controller loses 1 life." Each attacking creature is its own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
            that_creatures_controller_loses_1_life,
            "Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life.",
        ),
    ],
    ..oracle::MARCHESAS_DECREE
};
