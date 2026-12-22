use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Slivers you control get +1/+1 until end of turn if you're the monarch. Otherwise, you become the monarch." (CR 608.2c, 611.2c, 726.1):
/// one or the other, read as the ability resolves.
fn slivers_get_plus_one_or_become_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().player(item.controller).monarch {
        effects::subtype_you_control_get(g, item, Subtype::Sliver, 1, 1);
        return Ok(());
    }
    effects::become_monarch(g, item)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_ENTERS,
        slivers_get_plus_one_or_become_monarch,
        "When this creature enters, Slivers you control get +1/+1 until end of turn if you're the monarch. Otherwise, you become the monarch.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"When this creature enters, Slivers you control get +1/+1 until end of turn if you're the monarch. Otherwise, you become the monarch.\"",
    )],
    ..oracle::REGAL_SLIVER
};
