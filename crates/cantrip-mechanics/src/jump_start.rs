//! Jump-start (CR 702.133a): "You may cast this card from your graveyard if the resulting spell is an instant or sorcery spell
//! by discarding a card as an additional cost to cast it" and "If this spell was cast using its jump-start ability, exile this
//! card instead of putting it anywhere else any time it would leave the stack." Beacon Bolt, Chemister's Insight, Dihada's
//! Ploy, Direct Current, Gravitic Punch, Maximize Altitude, Maximize Velocity, Quasiduplicate, Radical Idea, Risk Factor,
//! Sonic Assault and Start the TARDIS print it.
//!
//! A card with jump-start lists `CAST` among its `exile_casts` and `EXILED_AS_IT_LEAVES_THE_STACK` first among its
//! `granted_replacements`, which the cast makes about the spell. It is a permission, not an alternative cost: the card is cast
//! for its mana cost, or an alternative cost it may be cast for, with the discard owed on top (CR 118.8, 601.2f), at the time a
//! card of its type may be cast (the rulings). The card may be cast from there by another permission too, and is then not
//! exiled by this one. "If the resulting spell is an instant or sorcery spell" has nothing to refuse on the cards above, whose
//! one face is an instant or a sorcery.

use cantrip_api::*;

use crate::{cast_from_your_graveyard, replacements};

/// "You may cast this card from your graveyard by discarding a card in addition to paying its other costs" (CR 702.133a).
pub const CAST: ExileCast = ExileCast {
    text: "Jump-start",
    additional: discard_cards(1),
    spell_replacement: Some(0),
    ..cast_from_your_graveyard::PERMISSION
};

/// "If this spell was cast using its jump-start ability, exile this card instead of putting it anywhere else any time it would
/// leave the stack" (CR 702.133a, 614.1a): as it resolves, is countered, or is returned to a hand or put into a library.
pub const EXILED_AS_IT_LEAVES_THE_STACK: GrantedReplacementDef = granted_replacement(
    ReplacementKind::ZoneChange,
    would_leave_the_stack,
    replacements::exile_instead_apply_granted,
    "exiled as it leaves the stack",
)
.text("Then exile this card.");

fn would_leave_the_stack(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == spell && z.from.is(ZoneKind::Stack) && !z.to.is(ZoneKind::Exile))
}
