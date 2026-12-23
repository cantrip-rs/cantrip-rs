use cantrip_api::intrinsic;
use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "counter that spell or ability unless its controller pays {1}" (CR 118.12a, 701.6a): asked and countered as ward does it.
fn counter_unless_its_controller_pays_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    if !g.may_pay_worded(g.item_asker(item, payer), intrinsic::ward_targeted_by(item), cost("{1}"), intrinsic::countered_unless_paid(item.subject))? {
        intrinsic::ward_counter(g, item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::you_or_your_permanent_targeted_by_an_opponent),
        counter_unless_its_controller_pays_one,
        "Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.",
    )],
    ..oracle::UNSETTLED_MARINER
};
