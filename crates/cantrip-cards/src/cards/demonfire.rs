use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{damage_target, history, targets, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "Demonfire deals X damage to any target. If a creature dealt damage this way would die this turn, exile it instead." The
/// replacement is the spell's own effect (CR 611.2c, 614.1a) on the permanent actually dealt damage by it (CR 120.3): none when the
/// damage was prevented or X is 0, and the one a redirection sent it to (CR 614.9). The recipient must be a creature when it would
/// die, even if it was a planeswalker when damaged.
fn demonfire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_target(g, item, 0, item.x);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for creature in dealt {
            exile_if_it_would_die(g, item, 0, creature);
        }
    });
    Ok(())
}

/// "... and the damage can't be prevented" (CR 615.12, 113.6) for this spell's own damage only: an instant or sorcery's rule while
/// it is a spell on the stack, as long as its controller has no cards in hand. Not the turn-wide "damage can't be prevented this
/// turn" of Skullcrack, which would stop prevention of other damage that turn.
fn this_spells_damage_cant_be_prevented_with_no_cards_in_hand(q: &dyn Query, asker: &Asker, source: ObjectId, _: Target, _: bool) -> bool {
    source == asker.source && you_have_no_cards_in_hand(q, asker)
}

/// "Hellbent — If you have no cards in hand, this spell can't be countered and the damage can't be prevented" (CR 101.2, 207.2c):
/// both halves ask the hand as the counter or the damage would happen, not as the spell was cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], demonfire),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    uncounterable_if: &[you_have_no_cards_in_hand],
    unpreventable_damage: &[this_spells_damage_cant_be_prevented_with_no_cards_in_hand],
    ..oracle::DEMONFIRE
};
