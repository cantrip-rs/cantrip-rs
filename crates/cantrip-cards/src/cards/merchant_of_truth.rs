use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control dies, investigate." (CR 701.16a): one Clue for each such creature. The trigger counts
/// Merchant of Truth itself and each other nontoken creature dying in the same event (CR 603.10a).
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "Clues you control have exalted." (CR 613.1f, 702.83): each Clue you control has its own instance of exalted, and each instance
/// triggers whichever creature of its controller attacks alone. Like First Sliver's Chosen, the grant goes through a delayed ability.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        investigate,
        "Whenever a nontoken creature you control dies, investigate.",
    )],
    delayed: &[triggers::EXALTED],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Clue) }>,
        statics::grant_delayed_ability,
        "Clues you control have exalted.",
    )],
    ..oracle::MERCHANT_OF_TRUTH
};

/// Clues come from the investigate above, so the card carries the Clue token.
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
