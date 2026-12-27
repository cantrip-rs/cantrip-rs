use cantrip_api::*;
use cantrip_mechanics::{fight, poison, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature you don't control. Each opponent gets a poison
/// counter." (CR 120.3, 609.7, 608.2b): with one target illegal no damage is dealt but the spell still resolves and the counters are
/// given; with both illegal it doesn't resolve at all.
fn bite_and_poison(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_bites_second(g, item)?;
    g.end_sentence();
    poison::each_opponent_gets(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], bite_and_poison),
    ..oracle::INFECTIOUS_BITE
};
