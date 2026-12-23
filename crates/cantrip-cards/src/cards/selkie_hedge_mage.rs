use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GainLife", "gain 3 life?", "", "Gain 3 life", "Don't gain life").amount(3);

/// "You may gain 3 life" (CR 608.2d, 119.3): asked as the ability resolves.
fn may_gain_3_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.gain_life(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_gain_3_life,
            "When this creature enters, if you control two or more Forests, you may gain 3 life.",
        )
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Forest) }>),
        triggered(
            triggers::THIS_ENTERS,
            effects::may_return_first_target_to_hand,
            "When this creature enters, if you control two or more Islands, you may return target tapped creature to its owner's hand.",
        )
        .targets(&[targets::TAPPED_CREATURE])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Island) }>),
    ],
    ..oracle::SELKIE_HEDGE_MAGE
};
