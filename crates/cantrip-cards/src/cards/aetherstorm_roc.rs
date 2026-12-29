use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question =
    Question::new("PayEnergyForACounterAndATap", "pay {cost} to put a +1/+1 counter on {subject} and tap the targeted creature?", "", "Pay {cost}", "Don't pay");

/// "You may pay {E}{E}. If you do, put a +1/+1 counter on it and tap up to one target creature defending player controls." (CR 118.12,
/// 115.6): the target, if any, was chosen as the trigger went on the stack; the payment is offered with none too.
fn may_pay_for_a_counter_and_a_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(2), &PAY)? {
        effects::plus_one_counter_on_this(g, item)?;
        if let Some(creature) = targets::object(g, item, 0) {
            g.tap(creature);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
            effects::you_get_energy::<1>,
            "Whenever this creature or another creature you control enters, you get {E} (an energy counter).",
        ),
        triggered(
            triggers::THIS_ATTACKS_SUBJECT,
            may_pay_for_a_counter_and_a_tap,
            "Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it and tap up to one target creature defending player controls.",
        )
        .targets(&[up_to_one(targets::creature_defending_player_controls)]),
    ],
    ..oracle::AETHERSTORM_ROC
};
