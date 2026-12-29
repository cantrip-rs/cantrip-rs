use cantrip_api::*;
use cantrip_mechanics::{exile_all_until_leaves, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Exile all creatures with power 5 or greater until this artifact leaves the battlefield" (CR 610.3): every one of them,
/// whoever controls it, by power as the ability resolves (the ruling), exiled together.
fn exile_the_powerful(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_all_until_leaves(g, item, |g, id| {
        let c = g.chars(id);
        c.is(CardType::Creature) && c.power.is_some_and(|power| power >= 5)
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_the_powerful,
        "When this artifact enters, exile all creatures with power 5 or greater until this artifact leaves the battlefield.",
    )],
    ..oracle::ALIGNED_HEDRON_NETWORK
};
