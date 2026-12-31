use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature. It gains indestructible until end of turn. Tap it." (CR 122.1, 702.12b, 701.26a):
/// three instructions on the Wolf (CR 608.2c), nothing for one that has left the battlefield (CR 400.7). It can be activated
/// while the Wolf is tapped (the ruling).
fn grow_and_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.end_sentence();
    effects::gain_indestructible_until_end_of_turn(g, item.object, item.object);
    g.end_sentence();
    g.tap(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            fight::this_fights_first_target,
            "When this creature enters, it fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
        ability(
            Cost::sacrifice(1, targets::filters::food),
            grow_and_tap,
            "Sacrifice a Food: Put a +1/+1 counter on this creature. It gains indestructible until end of turn. Tap it.",
        ),
    ],
    ..oracle::WICKED_WOLF
};
