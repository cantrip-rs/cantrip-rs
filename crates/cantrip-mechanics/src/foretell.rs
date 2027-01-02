//! Foretell (CR 702.143a): "During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a
//! later turn for its foretell cost." A special action (CR 116.2): no stack, nothing to respond to. Delayed Blast
//! Fireball and Saw It Coming print it.
//!
//! A card with foretell sets `foretell: Some(cost)` and lists `ABILITY`. The card is exiled face down (CR 702.143a; only
//! its owner may look at it) and its owner may cast it from there for the foretell cost on any later turn, with the card's
//! ordinary timing. "If this spell was foretold" is `was_foretold`, and "it becomes foretold" is `become_foretold`. Foretell given
//! to the cards in a player's hand is a rule of the permanent that gives it (`PlayRule::HandForetell`: Bohn, Beguiling Balladeer).

use cantrip_api::*;

/// The card, now face down in exile, becomes foretold (CR 702.143d): its owner may cast it for its foretell cost on any later turn,
/// whoever exiled it. A card with no foretell cost (a permanent that had copied The Foretold Soldier) can't be cast this way, though
/// its owner may look at it too, and one that did not reach exile is not foretold. Foretell's own special action and The Foretold
/// Soldier's "it becomes foretold" use it.
pub fn become_foretold(g: &mut dyn Game, exiled: ObjectId) {
    let card = g.obj(exiled);
    if let Some(cost) = g.card(card.card).foretell {
        allow_foretold(g, exiled, Some(cost), Foretell::Printed);
    } else if card.zone.is(ZoneKind::Exile) {
        // It is a foretold card all the same (CR 702.143d), one no cost casts: a permission that lets nothing be cast or
        // played records that, as `foretold_cards_in_exile` reads it, and lets its owner look at it.
        let owner = card.owner;
        g.look_at(owner, &[exiled]);
        g.allow_play(exiled, owner, PlayGrant { foretell: Foretell::Printed, spells: SpellsAllowed::None, ..PlayGrant::CAST });
    }
}

/// How many foretold cards `owner` has in exile (CR 702.143c-d): those exiled by foretell's special action, the card's own or the one
/// a rule gives a hand (`PlayRule::HandForetell`), and those an effect made foretold, each known by the permission it was given as it
/// became one, whatever it allows, and counted once. A token is no card (CR 108.2b). Alrund, God of the Cosmos prints it.
pub fn foretold_cards_in_exile(state: &GameState, owner: PlayerId) -> usize {
    state
        .zone(Zone::exile(owner))
        .iter()
        .filter(|&&card| state.obj(card).is_card() && state.permissions.iter().any(|p| p.what == Playable::Card(card) && p.grant.foretell != Foretell::No))
        .count()
}

/// "It becomes foretold. Its foretell cost is its mana cost reduced by {N}" (CR 702.143d): cast for the mana cost of the face cast,
/// less N generic mana. A card with a foretell cost of its own has both, and its owner chooses which to pay (Ethereal Valkyrie's
/// ruling).
pub fn become_foretold_for_mana_cost_less(g: &mut dyn Game, exiled: ObjectId, less: u8) {
    allow_foretold(g, exiled, None, Foretell::ManaCostLess(less));
    if g.card(g.obj(exiled).card).foretell.is_some() {
        become_foretold(g, exiled);
    }
}

fn allow_foretold(g: &mut dyn Game, exiled: ObjectId, instead: Option<ManaCost>, foretell: Foretell) {
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        let owner = g.obj(exiled).owner;
        g.allow_play(exiled, owner, PlayGrant { instead, foretell, later_turns: true, ..PlayGrant::CAST });
    }
}

/// "If this spell was foretold" (CR 702.143c): the spell was a foretold card before it was cast, which it was when it was cast for a
/// foretell cost. A copy of the spell was not cast, so it was not foretold (CR 707.10). Starnheim Unleashed and Poison the Cup ask it.
pub fn was_foretold(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().cast_of(spell).and_then(|cast| cast.granted_by()).is_some_and(|by| by.ability.is_foretold())
}

fn foretell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_face_down(&[item.object], None)[0];
    become_foretold(g, exiled);
    Ok(())
}

pub static ABILITY: AbilityDef = ability(cost("{2}"), foretell, "Foretell {2} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)")
    .timing(Timing::OwnTurn)
    .from(ZoneKind::Hand)
    .foretell();
