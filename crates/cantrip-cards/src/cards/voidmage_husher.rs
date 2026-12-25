use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets, triggers::{THIS_ENTERS, YOU_CAST_A_SPELL}};
use cantrip_oracle as oracle;

/// "When this creature enters, counter target activated ability. (Mana abilities can't be targeted.)" (CR 603.6a, 701.6a, 605.3b): the
/// ability is chosen as the trigger goes on the stack; it is countered as this resolves if it is still on the stack (CR 608.2b).
fn counter_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, counter_it, "When this creature enters, counter target activated ability. (Mana abilities can't be targeted.)")
            .targets(&[target(targets::activated_ability_filter)]),
        // "Whenever you cast a spell, you may return this creature to its owner's hand." (CR 603.5)
        triggered(YOU_CAST_A_SPELL, effects::may_return_this_to_hand, "Whenever you cast a spell, you may return this creature to its owner's hand."),
    ],
    ..oracle::VOIDMAGE_HUSHER
};
