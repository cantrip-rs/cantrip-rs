use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, return all other tapped creatures to their owners' hands." Every tapped creature on the
/// battlefield except this one, whoever controls it, goes to its owner's hand in one simultaneous move (CR 608.2f); a token returned
/// ceases to exist (CR 111.7). A creature that attacked and is still tapped is returned too.
fn return_all_other_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .collect();
    g.return_to_hand(&tapped);
    Ok(())
}

/// Morph {5}{U}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{5}{U}{U}")), "Morph {5}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        return_all_other_tapped_creatures,
        "When this creature is turned face up, return all other tapped creatures to their owners' hands.",
    )],
    ..oracle::THOUSAND_WINDS
};
