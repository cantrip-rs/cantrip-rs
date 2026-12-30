use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_TO_GAIN_TWO_LIFE: Question = Question::new("TorqueGainLife", "pay {cost} to gain 2 life?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, you gain 2 life" (CR 118.12): asked of the ability's controller, whoever cast the
/// spell.
fn pay_to_gain_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY_TO_GAIN_TWO_LIFE)? {
        g.end_sentence();
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_chosen_color),
        pay_to_gain_two_life,
        "Whenever a player casts a spell of the chosen color, you may pay {2}. If you do, you gain 2 life.",
    )],
    ..oracle::JEWELED_TORQUE
};
