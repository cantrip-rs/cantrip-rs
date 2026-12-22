use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_without_flying, have_reach};
use cantrip_oracle as oracle;

/// "Creatures with flying can block only creatures with flying" (CR 509.1b): a restriction Chaosphere makes on every such creature,
/// not an ability of the creatures, so one that has lost its other abilities and been given flying is held to it too.
fn flyers_block_only_flyers(q: &dyn Query, _: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    !q.chars(blocker).has(Keyword::Flying) || q.chars(attacker).has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    block_rules: &[flyers_block_only_flyers],
    statics: &[static_ability(
        Layer::Ability,
        creatures_without_flying,
        have_reach,
        "Creatures without flying have reach. (They can block creatures with flying.)",
    )],
    ..oracle::CHAOSPHERE
};
