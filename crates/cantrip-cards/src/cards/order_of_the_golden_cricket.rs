use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {W}. If you do, it gains flying until end of turn." (CR 508.1m, 608.2d,
/// 702.9a, 611.2a): the payment is chosen as the ability resolves, and the creature gains flying only if it was paid.
fn pay_for_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_gain_flying(g, item, cost("{W}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_for_flying,
        "Whenever this creature attacks, you may pay {W}. If you do, it gains flying until end of turn.",
    )],
    ..oracle::ORDER_OF_THE_GOLDEN_CRICKET
};
