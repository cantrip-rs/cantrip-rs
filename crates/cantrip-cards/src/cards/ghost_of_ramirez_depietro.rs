use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Ghost of Ramirez DePietro can't be blocked by creatures with toughness 3 or greater" (CR 509.1b): as the source, checked
/// on the blocker's current toughness when blockers are declared. Partner is characteristics only (CR 702.124a), as for Krark.
fn toughness_three_or_greater_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).toughness.unwrap_or(0) < 3
}

/// "Target card in a graveyard that was discarded or put there from a library this turn": a card in a graveyard (the
/// `CARD_IN_A_GRAVEYARD` filter, CR 400.1) that a discard put there this turn (CR 701.9) or that its owner's library put there
/// this turn, still there (`history::put_into_graveyard_from_library_this_turn`).
fn discarded_or_put_there_from_library_this_turn(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    let Target::Object(card) = target else { return false };
    (targets::CARD_IN_A_GRAVEYARD.filter)(q, asker, target)
        && (q.history().discarded_this_turn(card) || history::put_into_graveyard_from_library_this_turn(q, q.obj(card).owner).contains(&card))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::return_first_target_to_hand,
        "Whenever Ghost of Ramirez DePietro deals combat damage to a player, choose up to one target card in a graveyard that was discarded or put there from a library this turn. Put that card into its owner's hand.",
    )
    .targets(&[TargetSpec { filter: discarded_or_put_there_from_library_this_turn, ..targets::CARD_IN_A_GRAVEYARD }.optional()])],
    block_rules: &[toughness_three_or_greater_cant_block],
    ..oracle::GHOST_OF_RAMIREZ_DEPIETRO
};
