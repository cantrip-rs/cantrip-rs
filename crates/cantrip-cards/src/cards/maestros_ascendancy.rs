use cantrip_api::*;
use cantrip_mechanics::{history, replacements, targets};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard by sacrificing a creature in
/// addition to paying its other costs" (CR 601.3, 604.1): a permission for its controller ("you") only (`asker.controller`),
/// on their own turn (`turn.active`), used once per turn (`history::permission_used_this_turn`, as Lurrus's permission), for an
/// instant or sorcery card in their graveyard, cast for its mana cost (CR 118.8). The sacrifice is the additional cost of
/// `GrantedWay::additional`, paid as well as the mana cost.
fn cast_instant_or_sorcery_once(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let c = q.chars(card);
    if !(c.is(CardType::Instant) || c.is(CardType::Sorcery)) {
        return None;
    }
    let def = q.card(c.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

/// "If a spell cast this way would be put into your graveyard, exile it instead" (CR 614.1a): a replacement effect about the
/// spell cast by the permission (`GrantedWay::spell_replacement`), so only that spell's move from the stack (CR 400.7) into the
/// graveyard of the Ascendancy's controller ("your graveyard") is changed. Another card put into the graveyard meanwhile, such
/// as a creature sacrificed as the additional cost, is not. It is made as the spell is put on the stack (CR 601.2a), so it
/// applies though the Ascendancy has left.
fn exile_instead_applies(_: &dyn Query, asker: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == affected && z.is_card && z.from.is(ZoneKind::Stack) && z.to == Zone::graveyard(asker.controller))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard by sacrificing a creature in addition to paying its other costs.",
        cost: cast_instant_or_sorcery_once,
        permission: true,
        additional: Cost::sacrifice(1, targets::filters::creature),
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    // "If a spell cast this way would be put into your graveyard, exile it instead": a replacement about the spell the way casts
    // (`GrantedWay::spell_replacement`), so a spell cast from the graveyard any other way goes where it normally would.
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, exile_instead_applies, replacements::exile_instead_apply_granted, "exile it instead of putting it into your graveyard")
        .text("If a spell cast this way would be put into your graveyard, exile it instead.")],
    ..oracle::MAESTROS_ASCENDANCY
};
