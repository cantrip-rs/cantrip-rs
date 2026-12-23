use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        four_or_more_instants_and_sorceries,
        statics::plus_pt::<3, 1>,
        "As long as there are four or more instant and/or sorcery cards in your graveyard, this creature gets +3/+1.",
    )],
    abilities: &[ability(
        cost("{T}").and(discard_cards(1)),
        library::exile_top_choose_one_play_this_turn::<2>,
        "{T}, Discard a card: Exile the top two cards of your library, then choose one of them. You may play that card this turn.",
    )],
    ..oracle::MAGMATIC_CHANNELER
};

/// "As long as there are four or more instant and/or sorcery cards in your graveyard" (CR 604.2): counted as the layers make the
/// cards, and only for this creature (`source`).
fn four_or_more_instants_and_sorceries(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && statics::instant_and_sorcery_cards_in_your_graveyard(q, source) >= 4
}
