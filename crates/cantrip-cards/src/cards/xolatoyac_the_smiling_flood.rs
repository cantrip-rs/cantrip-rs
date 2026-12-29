use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, untap each permanent you control with a counter on it." (CR 122.1, 701.26b): a counter
/// of any kind, the permanents its controller controls as it resolves, untapped together.
fn untap_your_permanents_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).has_counters()).collect();
    g.untap_together(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            lands::flood_target_land,
            "Whenever Xolatoyac enters or attacks, put a flood counter on target land. That land is an Island in addition to its other types for as long as it has a flood counter on it.",
        )
        .targets(&[targets::LAND]),
        triggered(
            triggers::YOUR_END_STEP,
            untap_your_permanents_with_a_counter,
            "At the beginning of your end step, untap each permanent you control with a counter on it.",
        ),
    ],
    ..oracle::XOLATOYAC_THE_SMILING_FLOOD
};
