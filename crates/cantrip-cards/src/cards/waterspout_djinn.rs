use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "An untapped Island you control" (CR 109.5, 110.5): an Island on the battlefield that is untapped. The cost only offers the
/// paying player's own permanents, so no controller check is needed.
fn untapped_island(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    !q.obj(id).tapped && targets::filters::land_type::<{ lands::sub(Subtype::Island) }>(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, sacrifice this creature unless you return an untapped Island you control to its owner's hand."
        // (CR 603.2, 118.12): the return is the payment; with no untapped Island, or the payment declined, it is sacrificed.
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(1, untapped_island)),
            "At the beginning of your upkeep, sacrifice this creature unless you return an untapped Island you control to its owner's hand.",
        ),
    ],
    ..oracle::WATERSPOUT_DJINN
};
