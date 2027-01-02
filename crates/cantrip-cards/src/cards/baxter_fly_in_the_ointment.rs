use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS_OR_ATTACKS, YOU_DRAW_A_CARD}};
use cantrip_oracle as oracle;

/// "Whenever Baxter enters or attacks, each creature you control with a counter on it gains flying until end of turn" (CR 702.9b,
/// 611.2c): the creatures with a counter as the ability resolves, none that gets one later.
fn flying_for_countered_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Flying], |g: &dyn Game, id: ObjectId| g.obj(id).counters_in_all() > 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            flying_for_countered_creatures,
            "Whenever Baxter enters or attacks, each creature you control with a counter on it gains flying until end of turn.",
        ),
        triggered(
            YOU_DRAW_A_CARD,
            effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 1>,
            "Whenever you draw a card, put a +1/+1 counter on Baxter.",
        ),
    ],
    ..oracle::BAXTER_FLY_IN_THE_OINTMENT
};
