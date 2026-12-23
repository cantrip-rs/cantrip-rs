use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You can't cast more than one spell each turn." (CR 101.2, 601.3). Only its controller is bound: `cast_limit` binds
/// every player (Archon of Emeria), so it is not used here. A player's casts this turn are the history's casts by them
/// (CR 601.2i).
fn one_spell_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId, _: Zone) -> bool {
    player != asker.controller || q.history().casts_by(player).next().is_none()
}

/// "You may play lands and cast spells from your graveyard." (CR 604, 601.3): a way the permanent gives, a permission for
/// the card's own mana cost (`GrantedWay::permission`) so an alternative cost may be paid instead, as Lurrus does. Only
/// its controller casts from their graveyard; the default `from` is the graveyard.
fn cast_spell_from_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller {
        return None;
    }
    Some(Cost::mana(q.card(q.chars(card).card).cost))
}

/// "If a card would be put into your graveyard from anywhere, exile it instead." (CR 614.1a). A card, so not a token, and
/// headed for the graveyard of the player who controls this enchantment (as Yawgmoth's Will does for its controller).
fn exile_instead_applies(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.is_card && z.to == Zone::graveyard(asker.controller))
}

pub static CARD: CardDef = CardDef {
    // "You may play lands ... from your graveyard" (CR 305.1): each land play still uses the land drop (CR 305.2).
    play_rules: &[PlayRule::LandsFromGraveyard],
    cast_rules: &[one_spell_each_turn],
    granted_ways: &[GrantedWay { text: "You may play lands and cast spells from your graveyard.", cost: cast_spell_from_graveyard, permission: true, ..GrantedWay::CAST }],
    replacements: &[replacement(ReplacementKind::ZoneChange, exile_instead_applies, cantrip_mechanics::replacements::exile_instead_apply, "If a card would be put into your graveyard from anywhere, exile it instead.")],
    ..oracle::YAWGMOTHS_AGENDA
};
