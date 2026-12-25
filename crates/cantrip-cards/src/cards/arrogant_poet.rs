use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may pay 2 life. If you do, it gains flying until end of turn" (CR 118.12, 119.4): the attack trigger's controller
/// is asked as it resolves.
fn may_pay_2_life_to_fly(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_gain_flying(g, item, life(2))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_pay_2_life_to_fly,
        "Whenever this creature attacks, you may pay 2 life. If you do, it gains flying until end of turn.",
    )],
    ..oracle::ARROGANT_POET
};
