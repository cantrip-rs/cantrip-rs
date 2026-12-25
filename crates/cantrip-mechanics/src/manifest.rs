//! Manifest (CR 701.40): "To manifest a card, put it onto the battlefield face down as a 2/2 creature. ... Turn it face
//! up any time for its mana cost if it's a creature card." Reality Shift, Soul Summons and many more manifest the top card of
//! a library, Ethereal Ambush the top two, Scroll of Fate and Kozilek, the Broken Reality cards from a hand, Ghastly
//! Conscription and Jeskai Infiltrator a shuffled pile exiled face down, and manifest dread (`manifest_dread`) manifests one of
//! the top two of a library.
//!
//! What a manifested permanent is, and turning it face up, are the rules' (`FaceDown::Manifested`).

use crate::top_of_library;
use cantrip_api::*;

/// `player` manifests `card` (CR 701.40a): it enters under their control face down, untapped. The manifested permanent,
/// or None when the card did not enter face down (CR 701.40f: a rule or effect kept it from entering).
pub fn manifest(g: &mut dyn Game, player: PlayerId, card: ObjectId) -> Result<Option<ObjectId>, Suspend> {
    g.put_onto_battlefield_face_down(card, player, FaceDown::Manifested, false)
}

/// `player` manifests `cards`: those from a library one at a time (CR 701.40e), the rest - cards in a hand (Scroll of Fate), or
/// exiled in a face-down pile (Ghastly Conscription, Jeskai Infiltrator) - all at once (CR 110.2a), after them. The manifested
/// permanents, in the order manifested: a card that did not enter face down (CR 701.40f, 400.7) is not among them.
pub fn manifest_cards(g: &mut dyn Game, player: PlayerId, cards: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let (from_library, rest): (Vec<ObjectId>, Vec<ObjectId>) = cards.iter().copied().partition(|&c| g.obj(c).zone.is(ZoneKind::Library));
    let mut manifested = Vec::with_capacity(cards.len());
    for card in from_library {
        manifested.extend(manifest(g, player, card)?);
    }
    if !rest.is_empty() {
        manifested.extend(g.put_all_onto_battlefield_face_down(&rest, player, FaceDown::Manifested, false)?.into_iter().flatten());
    }
    Ok(manifested)
}

/// `player` manifests the top card of their own library (CR 701.40a): the manifested permanent, or None with an empty
/// library (nothing happens) or a card that did not enter face down.
pub fn manifest_top_of_library(g: &mut dyn Game, player: PlayerId) -> Result<Option<ObjectId>, Suspend> {
    manifest_top_of(g, player, player)
}

/// `player` manifests the top card of `library`'s owner's library (CR 701.40a, 110.2a): it enters under `player`'s control and
/// its owner may not look at it (CR 708.5). None as `manifest_top_of_library`. Thieving Amalgam and Orochi Soul-Reaver manifest
/// from another player's library.
pub fn manifest_top_of(g: &mut dyn Game, player: PlayerId, library: PlayerId) -> Result<Option<ObjectId>, Suspend> {
    let Some(&top) = top_of_library(g, library, 1).first() else { return Ok(None) };
    manifest(g, player, top)
}

/// "Manifest the top card of your library" as a whole effect (CR 701.40a): the controller of the spell or ability does it, whoever
/// controls its source. Soul Summons, Sultai Emissary, Whisperwood Elemental and Mastery of the Unseen print it.
pub fn controller_manifests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    manifest_top_of_library(g, item.controller).map(|_| ())
}

/// "Manifest the top card of your library, then put `count` +1/+1 counters on it" (CR 701.40a, 122.1, 608.2c): on the face-down
/// permanent, which keeps them as it is turned face up (CR 708.8). With an empty library, or a card kept from entering, there is
/// nothing to put them on. Formless Nurturing (one), Fierce Invocation (two) and Wildcall (X) print it.
pub fn manifest_then_plus_one_counters(g: &mut dyn Game, item: &StackItem, count: i32) -> Result<(), Suspend> {
    if let Some(creature) = manifest_top_of_library(g, item.controller)? {
        g.end_sentence();
        g.add_counters(creature, CounterKind::PlusOne, count);
    }
    Ok(())
}

/// "When this enchantment enters, it becomes an Aura with enchant creature. Manifest the top card of your library and attach
/// this enchantment to it." It gains the Aura subtype (CR 613.1d) and enchant creature (CR 613.1f: the card's
/// `becomes_aura_enchant`), for as long as it is this object. An enchantment no longer on the battlefield becomes nothing and is
/// attached to nothing (CR 400.7), and its controller still manifests; one with nothing manifested is an Aura attached to
/// nothing, put into its owner's graveyard as a state-based action (CR 704.5m). Cloudform, Lightform and Rageform print it.
pub fn becomes_an_aura_on_a_manifested_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        instruction(g, |g| {
            g.add_effect(item.object, item.object, EffectKind::AddSubtype(Subtype::Aura), Duration::Indefinite);
            g.add_effect(item.object, item.object, EffectKind::Enchant(item.ability.card), Duration::Indefinite);
        });
        g.end_sentence();
    }
    if let Some(creature) = manifest_top_of_library(g, item.controller)? {
        g.attach(item.object, creature);
    }
    Ok(())
}

/// "Exile [these] in a face-down pile, shuffle that pile, then manifest those cards" (CR 406.3, 701.40a, 608.2c): `player` manifests, all
/// at once, in the shuffled order (`library::exile_in_a_shuffled_pile`), so nobody else learns which permanent is which card. Ghastly Conscription and Jeskai Infiltrator print it.
pub fn exile_in_a_shuffled_pile_then_manifest(g: &mut dyn Game, player: PlayerId, pile: &[ObjectId]) -> Result<(), Suspend> {
    let shuffled = crate::library::exile_in_a_shuffled_pile(g, pile);
    manifest_cards(g, player, &shuffled).map(|_| ())
}
