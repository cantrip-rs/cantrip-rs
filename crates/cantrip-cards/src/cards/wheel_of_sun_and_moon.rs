use cantrip_api::*;
use cantrip_mechanics::replacements::bottom_of_its_owners_library_instead_apply;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "If a card would be put into enchanted player's graveyard from anywhere" (CR 614.1a, 108.2): from any zone, a resolved spell's card too;
/// a token or a copy of a spell is no card (the rulings).
fn a_card_to_enchanted_players_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Some(enchanted) = q.state().obj(asker.source).attached_player else { return false };
    matches!(proposal, Proposal::ZoneChange(z) if z.is_card && z.to == Zone::graveyard(enchanted))
}

/// "... instead that card is revealed and put on the bottom of that player's library" (CR 701.20a): the player's own library, as only
/// cards they own go to their graveyard (CR 400.3).
fn revealed_and_put_on_the_bottom(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    bottom_of_its_owners_library_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.reveal = true;
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        a_card_to_enchanted_players_graveyard,
        revealed_and_put_on_the_bottom,
        "reveals it and puts it on the bottom of its owner's library instead",
    )],
    ..oracle::WHEEL_OF_SUN_AND_MOON
};
