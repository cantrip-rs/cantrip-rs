use cantrip_api::pay::{Act, Does, PayRule, Zones, chosen};
use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put a card from your hand on top of your library" as a cost (CR 118.3, 601.2h by way of 602.2b).
static PUT_ON_TOP: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::HAND, Zones::LIBRARY).counting(),
    takes: chosen::of_hand,
    pay: |g, _, chosen| {
        g.put_into_library(chosen, LibraryPlace::Top);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, _| "Put a card from your hand on top of your library".into(),
    ..PayRule::NOTHING
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        part(&PUT_ON_TOP, 1),
        effects::return_this_to_hand,
        "Put a card from your hand on top of your library: Return this creature to its owner's hand.",
    )],
    ..oracle::LEASHLING
};
