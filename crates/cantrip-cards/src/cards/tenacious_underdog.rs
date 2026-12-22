use cantrip_api::*;
use cantrip_mechanics::blitz;
use cantrip_oracle as oracle;

/// "Blitz—{2}{B}{B}, Pay 2 life." (CR 702.152a, 118.8): the life is paid with the mana.
const COST: Cost = cost("{2}{B}{B}").and(life(2));

pub static CARD: CardDef = CardDef {
    // The second way is "you may cast this card from your graveyard using its blitz ability": the same cost, from there.
    ways: &[
        blitz::way_with_cost(COST, "Blitz\u{2014}{2}{B}{B}, Pay 2 life"),
        blitz::from_graveyard(COST, "Blitz\u{2014}{2}{B}{B}, Pay 2 life (from your graveyard)"),
    ],
    end_step_riders: blitz::RIDERS_OF_BOTH_WAYS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::TENACIOUS_UNDERDOG
};
