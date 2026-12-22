use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Sonic Blaster" (CR 603.2, 120.3): the number of spells its controller has cast this turn is read as the trigger resolves,
/// so it counts this creature's own spell and any cascade spell cast before it (CR 601.2i, 400.7). Every spell counts, countered
/// ones too, and it is dealt to the target chosen as the trigger went on the stack.
fn sonic_blaster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = {
        let q: &dyn Query = g;
        q.history().casts_by(item.controller).count()
    };
    damage_target(g, item, 0, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggered(
            triggers::THIS_ENTERS,
            sonic_blaster,
            "Sonic Blaster \u{2014} When this creature enters, it deals damage equal to the number of spells you've cast this turn to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::NOISE_MARINE
};
