use cantrip_api::*;
use cantrip_mechanics::{effects, populate, targets};
use cantrip_oracle as oracle;

/// "Another permanent you control" (CR 109.5): a permanent its controller controls, other than the source of the cost. The
/// counter costs' filter sees every permanent the payer controls, the source among them, so it is left out here.
fn another_permanent(_: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(remove_counters_among(1, another_permanent)),
            populate::populate,
            "{T}, Remove a counter from another permanent you control: Populate. Activate only as a sorcery. (Create a token that's a copy of a creature token you control.)",
        )
        .sorcery_speed(),
        ability(
            TAP.and(sacrifice(1, targets::filters::another_creature)),
            effects::proliferate,
            "{T}, Sacrifice another creature: Proliferate. Activate only as a sorcery. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
        )
        .sorcery_speed(),
    ],
    ..oracle::XAVIER_SAL_INFESTED_CAPTAIN
};
