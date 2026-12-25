use cantrip_api::*;
use cantrip_mechanics::{copy, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy that spell or ability for each other permanent or player the spell or ability could target."
fn copy_for_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let original = g.state().target(item, 0);
    copy::copy_for_each_other_it_could_target(g, item, original, |_, _| true)
}

/// Flash is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        copy_for_each_other,
        "When this creature enters, if you cast it from your hand, choose target spell or ability that targets only a single permanent or player. Copy that spell or ability for each other permanent or player the spell or ability could target. Each copy targets a different one of those permanents and players.",
    )
    .targets(&[target(targets::targets_only_a_single_permanent_or_player)])
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::RADIANT_PERFORMER
};
