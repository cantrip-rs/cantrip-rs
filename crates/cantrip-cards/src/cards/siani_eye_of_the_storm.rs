use cantrip_api::*;
use cantrip_mechanics::{scry, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever Siani attacks, scry X, where X is the number of attacking creatures with flying" (CR 701.22a, 608.2h): counted as
/// the ability resolves, over every attacking creature, Siani included while it attacks.
fn scry_for_attacking_flyers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let flyers = g.state().attackers.iter().filter(|a| g.chars(a.id).keywords.has(Keyword::Flying)).count();
    scry(g, item.controller, item.object, flyers)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        scry_for_attacking_flyers,
        "Whenever Siani attacks, scry X, where X is the number of attacking creatures with flying.",
    )],
    ..oracle::SIANI_EYE_OF_THE_STORM
};
