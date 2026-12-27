use cantrip_api::*;
use cantrip_mechanics::effects::all_creatures_get_and_replacement_this_turn;
use cantrip_mechanics::replacements::{exile_instead_apply_granted, opponents_creature_would_die};
use cantrip_oracle as oracle;

/// "If a creature an opponent controls would die this turn" (CR 614.1a, 700.4): read for every creature then, whenever it
/// would, not only the ones on the battlefield as the spell resolves (the ruling). "Opponent" is the spell's controller's.
fn would_die(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    opponents_creature_would_die(q, asker, proposal)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], all_creatures_get_and_replacement_this_turn::<-2, -2>),
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, would_die, exile_instead_apply_granted, "exiled instead of dying")
        .text("If a creature an opponent controls would die this turn, exile it instead.")],
    ..oracle::MALICIOUS_ECLIPSE
};
