use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, replacements};
use cantrip_oracle as oracle;

/// "You may cast instant and sorcery spells from the top of your graveyard" (CR 601.3, 404.2): the card that is on top as it is cast,
/// if it is an instant or a sorcery card, so each spell cast uncovers the next one.
fn instant_or_sorcery_on_top_of_your_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if q.state().graveyard_cards(asker.controller).last() != Some(card) {
        return None;
    }
    cast_from_your_graveyard::card_of_type::<{ CardType::Instant as u8 }>(q, asker, card, player)
        .or_else(|| cast_from_your_graveyard::card_of_type::<{ CardType::Sorcery as u8 }>(q, asker, card, player))
}

/// "If a spell cast this way would be put into a graveyard" (CR 614.1a, 608.2n, 701.6a): as it resolves or as it is countered.
fn the_spell_would_go_to_a_graveyard(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == spell && z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Graveyard))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        cast_from_your_graveyard::until_end_of_turn_by_the_first_lasting_way,
        "{3}, {T}: Until end of turn, you may cast instant and sorcery spells from the top of your graveyard. If a spell cast this way would be put into a graveyard, exile it instead.",
    )],
    lasting_ways: &[GrantedWay {
        text: "Until end of turn, you may cast instant and sorcery spells from the top of your graveyard.",
        cost: instant_or_sorcery_on_top_of_your_graveyard,
        permission: true,
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        the_spell_would_go_to_a_graveyard,
        replacements::exile_instead_apply_granted,
        "exiled instead of put into a graveyard",
    )
    .text("If a spell cast this way would be put into a graveyard, exile it instead.")],
    // "The top of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::B_SIUM_STRIP
};
