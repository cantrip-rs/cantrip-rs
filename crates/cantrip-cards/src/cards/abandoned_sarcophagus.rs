use cantrip_api::*;
use cantrip_mechanics::{cycling, replacements};
use cantrip_oracle as oracle;

/// "You may cast spells that have a cycling ability from your graveyard" (CR 601.3, 604.1): a permission
/// (`GrantedWay::permission`), so an alternative cost may be paid instead of the mana cost. A spell of any type and with any
/// cycling ability, typecycling too (CR 702.29f), judged as it would be cast; a card with no mana cost, a land among them, can't be
/// cast for it (CR 118.6, 305.9). It lets nothing be cycled from there (the rulings).
fn with_cycling_from_your_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.obj(card).owner != player || !cycling::has_cycling(q, card) {
        return None;
    }
    let def = q.card(q.chars(card).card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

/// "If a card that has a cycling ability would be put into your graveyard from anywhere and it wasn't cycled" (CR 614.1a): a card, not
/// a token, with the ability as it is where it leaves from - so not a permanent that has lost its abilities (the rulings) - bound
/// for this ability's controller's graveyard, unless it is discarded to pay for that ability (`ZoneChange::cycled`).
fn uncycled_card_with_cycling_to_your_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::card_or_token_to_your_graveyard(q, asker, proposal)
        && matches!(proposal, Proposal::ZoneChange(z) if z.is_card && !z.cycled && cycling::has_cycling(q, z.object))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "You may cast spells that have a cycling ability from your graveyard.",
        cost: with_cycling_from_your_graveyard,
        permission: true,
        ..GrantedWay::CAST
    }],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        uncycled_card_with_cycling_to_your_graveyard,
        replacements::exile_instead_apply,
        "If a card that has a cycling ability would be put into your graveyard from anywhere and it wasn't cycled, exile it instead.",
    )],
    ..oracle::ABANDONED_SARCOPHAGUS
};
