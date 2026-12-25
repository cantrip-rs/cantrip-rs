use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{spent, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest on
/// the bottom of your library in any order." (CR 608.2c, 401.4): the three are looked at, one is taken, and the rest go to the
/// bottom together in the order their owner arranges them.
fn look_at_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            look_at_three,
            "When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest on the bottom of your library in any order.",
        ),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::W as u8 }>,
            "When this creature enters, sacrifice it unless {W} was spent to cast it.",
        ),
    ],
    ..oracle::COURT_HUSSAR
};
