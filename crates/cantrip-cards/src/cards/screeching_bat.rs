use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature." (CR 603.5, 701.27a): the
/// optional payment is asked as the upkeep trigger resolves. Both faces print the same ability.
fn may_pay_to_transform_at_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_transform(g, item, mana("{2}{B}{B}"))
}

/// Stalking Vampire: the same upkeep ability as the front face.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_pay_to_transform_at_upkeep,
        "At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.",
    )],
    ..oracle::STALKING_VAMPIRE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_pay_to_transform_at_upkeep,
        "At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::SCREECHING_BAT
};
