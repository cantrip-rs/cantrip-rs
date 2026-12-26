use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, history, replacements, targets};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard by sacrificing a creature in
/// addition to paying its other costs" (CR 601.3, 604.1): a permission for its controller ("you") only (`asker.controller`),
/// on their own turn (`turn.active`), used once per turn (`history::permission_used_this_turn`, as Lurrus's permission), for an
/// instant or sorcery card in their graveyard, cast for its mana cost (CR 118.8). The sacrifice is the additional cost of
/// `GrantedWay::additional`, paid as well as the mana cost.
fn cast_instant_or_sorcery_once(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    cast_from_your_graveyard::instant_or_sorcery_card(q, asker, card, player)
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
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, replacements::cast_spell_would_go_to_your_graveyard, replacements::exile_instead_apply_granted, "exile it instead of putting it into your graveyard")
        .text("If a spell cast this way would be put into your graveyard, exile it instead.")],
    ..oracle::MAESTROS_ASCENDANCY
};
