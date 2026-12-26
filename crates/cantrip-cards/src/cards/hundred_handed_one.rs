use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{3}{W}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

/// "As long as this creature is monstrous, it can block an additional ninety-nine creatures each combat." (CR 509.1a): a
/// `block_capacities` rule of the creature's own, read whenever blocks are counted (CR 613.1f), that holds only while the
/// creature is monstrous (CR 701.37b, a fact about the creature rather than an ability it has).
fn ninety_nine_more_while_monstrous(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    if source == blocker && q.state().obj(source).marks.monstrous { Some(BlockCapacity::Additional(99)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}{W}{W}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_reach,
        "As long as this creature is monstrous, it has reach and can block an additional ninety-nine creatures each combat.",
    )],
    block_capacities: &[ninety_nine_more_while_monstrous],
    ..oracle::HUNDRED_HANDED_ONE
};
