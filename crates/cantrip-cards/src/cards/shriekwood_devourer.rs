use cantrip_api::*;
use cantrip_mechanics::{targets, triggers, untap};
use cantrip_oracle as oracle;

/// "Untap up to X lands, where X is the greatest power among those creatures" (CR 608.2h): the greatest power among the
/// attackers of the batch, read as the trigger resolves (last known information if one has left the battlefield); a power
/// below 0 counts as 0 (CR 107.1b).
fn untap_up_to_greatest_power_among_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = g.event_objects(item).iter().map(|&a| targets::power_or_last_known(g, a)).max().unwrap_or(0);
    untap::up_to_x_lands(g, item.object, item.controller, u32::try_from(greatest).unwrap_or(0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_you_control_attacks),
        untap_up_to_greatest_power_among_attackers,
        "Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest power among those creatures.",
    )
    .once_per_batch()],
    ..oracle::SHRIEKWOOD_DEVOURER
};
