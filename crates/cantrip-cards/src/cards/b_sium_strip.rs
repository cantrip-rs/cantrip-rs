use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, replacements};
use cantrip_oracle as oracle;

/// "You may cast instant and sorcery spells from the top of your graveyard" (CR 601.3, 404.2): the card that is on top as it is cast,
/// if it is an instant or a sorcery card, so each spell cast uncovers the next one.
fn instant_or_sorcery_on_top_of_your_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if q.state().graveyard_cards(asker.controller).last() != Some(card) {
        return None;
    }
    cast_from_your_graveyard::instant_or_sorcery_card(q, asker, card, player)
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
    granted_replacements: &[replacements::SPELL_EXILED_INSTEAD_OF_A_GRAVEYARD],
    // "The top of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::B_SIUM_STRIP
};
