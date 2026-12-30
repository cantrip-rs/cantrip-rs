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
//!
//! A card that gives jump-start to a card in a graveyard for the turn (`first_target_gains_it`: Filigree Racer) lists `GIVEN` among its
//! `delayed`, `GIVEN_WAY` first among its `lasting_ways` and `EXILED_AS_IT_LEAVES_THE_STACK` first among its `granted_replacements`.

use cantrip_api::*;

use crate::{cast_from_your_graveyard, replacements};

const NAME: &str = "Jump-start";

/// "You may cast this card from your graveyard by discarding a card in addition to paying its other costs" (CR 702.133a).
pub const CAST: ExileCast = ExileCast {
    text: NAME,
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

/// Jump-start as an effect gives it to a card (CR 613.1f), to list among the giving card's `delayed`. It changes no characteristic: it
/// is what `GIVEN_WAY` looks for on a card.
pub const GIVEN: AbilityDef = granted_static(Layer::Ability, changes_nothing, NAME);

fn changes_nothing(_: &dyn LayerQuery, _: ObjectId, _: &mut Chars) {}

/// Whether the object has a jump-start an effect gave it (`GIVEN`), among the abilities the layers leave it (CR 613.1f).
fn has_been_given_it(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).abilities().filter(|r| r.is_delayed()).any(|r| {
        matches!(q.card(r.card).delayed.get((r.index - AbilityRef::DELAYED) as usize), Some(AbilityDef::Static(s)) if s.text == NAME)
    })
}

/// The cast a given jump-start allows (CR 702.133a), of the cards that have it: a permission, as `CAST` is, with the same discard owed
/// on top of the card's costs and the same exile after.
pub const GIVEN_WAY: GrantedWay = GrantedWay {
    text: NAME,
    cost: |q, asker, card, player| cast_from_your_graveyard::instant_or_sorcery_card(q, asker, card, player).filter(|_| has_been_given_it(q, card)),
    permission: true,
    additional: discard_cards(1),
    spell_replacement: Some(0),
    ..GrantedWay::CAST
};

/// "Target instant or sorcery card in your graveyard gains jump-start until end of turn" (CR 702.133a, 611.2a): the target, if it is
/// still legal, gets the card's `delayed` ability number `given` (`GIVEN`), and its owner may cast it by `GIVEN_WAY` while it has it.
/// Filigree Racer prints it.
pub fn first_target_gains_it(g: &mut dyn Game, item: &StackItem, given: u8) {
    let Some(card) = crate::targets::object(g, item, 0) else { return };
    // One instruction: the ability and the leave to cast by it.
    instruction(g, |g| {
        g.add_effect(item.object, card, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, given)), Duration::EndOfTurn);
        g.give_a_way_this_turn(item, item.controller, 0, false);
    });
}

fn would_leave_the_stack(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == spell && z.from.is(ZoneKind::Stack) && !z.to.is(ZoneKind::Exile))
}
