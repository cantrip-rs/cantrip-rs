use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURE_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "... and the damage can't be prevented" (CR 615.12, 113.6) for this spell's own damage only: an instant or sorcery's rule while
/// it is a spell on the stack, as long as its controller has no cards in hand. Not the turn-wide "damage can't be prevented this
/// turn" of Skullcrack, which would stop prevention of other damage that turn.
fn this_spells_damage_cant_be_prevented_with_no_cards_in_hand(q: &dyn Query, asker: &Asker, source: ObjectId, _: Target, _: bool) -> bool {
    source == asker.source && you_have_no_cards_in_hand(q, asker)
}

/// "Hellbent — If you have no cards in hand, this spell can't be countered and the damage can't be prevented" (CR 101.2, 207.2c):
/// both halves ask the hand as the counter or the damage would happen, not as the spell was cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_any_target_exile_a_creature_that_would_die(g, item, item.x)),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    uncounterable_if: &[you_have_no_cards_in_hand],
    unpreventable_damage: &[this_spells_damage_cant_be_prevented_with_no_cards_in_hand],
    ..oracle::DEMONFIRE
};
