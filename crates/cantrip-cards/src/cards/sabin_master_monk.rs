use cantrip_api::*;
use cantrip_mechanics::blitz;
use cantrip_oracle as oracle;

/// "Blitz—{2}{R}{R}, Discard a card." (CR 702.152a, 118.8): the card is discarded as the mana is paid.
const COST: Cost = cost("{2}{R}{R}").and(discard_cards(1));

pub static CARD: CardDef = CardDef {
    // The second way is "you may cast this card from your graveyard using its blitz ability": the same cost, from there.
    ways: &[
        blitz::way_with_cost(COST, "Blitz\u{2014}{2}{R}{R}, Discard a card"),
        blitz::from_graveyard(COST, "Blitz\u{2014}{2}{R}{R}, Discard a card (from your graveyard)"),
    ],
    end_step_riders: blitz::RIDERS_OF_BOTH_WAYS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::SABIN_MASTER_MONK
};
