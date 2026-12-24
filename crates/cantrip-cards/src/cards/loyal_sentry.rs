use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Destroy that creature and this creature." (CR 701.8a): both at once; the blocked creature also when this one has already left.
fn destroy_blocked_creature_and_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(blocked) = item.subject else { return Ok(()) };
    g.destroy_all(&[blocked, item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
        destroy_blocked_creature_and_this,
        "When this creature blocks a creature, destroy that creature and this creature.",
    )],
    ..oracle::LOYAL_SENTRY
};
