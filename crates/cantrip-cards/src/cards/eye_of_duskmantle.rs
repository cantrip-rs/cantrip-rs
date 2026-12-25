use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "You may play lands and cast spells from among cards in your graveyard you've surveilled this turn. If you cast a spell this way, you
/// pay life equal to its mana value rather than paying its mana cost" (CR 305.1, 601.3, 118.9): a card a surveil put there this turn
/// (CR 701.25a) that has not moved since (CR 400.7). The life is the face's cast, X in its cost 0 (CR 107.3b), and an alternative cost,
/// so no other is paid with it (CR 118.9a). A land has no cost, and any answer lets it be played (`GrantedWay::lands`).
fn from_among_surveilled_cards(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller {
        return None;
    }
    let (_, reason) = history::put_into_graveyard_this_turn(q, card)?;
    (reason == ZoneReason::Surveil).then(|| Cost::pay_life(q.mana_value(card)))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "You may play lands and cast spells from among cards in your graveyard you've surveilled this turn. If you cast a spell this way, you pay life equal to its mana value rather than paying its mana cost.",
        cost: from_among_surveilled_cards,
        lands: true,
        ..GrantedWay::CAST
    }],
    ..oracle::EYE_OF_DUSKMANTLE
};
