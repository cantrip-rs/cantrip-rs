use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks a creature without flying" (CR 509.3b, 702.9): the block of a creature without flying, declared
/// by this creature. The flying check is the one `this_blocks_a_creature_with_flying` makes, negated.
fn this_blocks_a_creature_without_flying(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if *blocker == asker.source && !targets::has_flying_creature(q, *attacker) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, this_blocks_a_creature_without_flying),
        effects::this_gets_and_gains_first_strike::<1, 0>,
        "Whenever this creature blocks a creature without flying, this creature gets +1/+0 and gains first strike until end of turn.",
    )],
    ..oracle::CRIMSON_ROC
};
