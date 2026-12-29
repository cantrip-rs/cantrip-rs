use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each other artifact you control" (CR 601.2f, 602.2b, 118.7a): the artifacts counted as
/// the cost is determined, the permanents of the activating player, not this creature.
fn less_per_other_artifact(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let others = q
        .permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| id != asker.source && q.chars(id).is(CardType::Artifact))
        .count();
    CostDelta::less(others as u32)
}

pub static CARD: CardDef = CardDef {
    // "This creature can block only creatures with flying."
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    abilities: &[ability(cost("{6}{B}"), adapt::adapt_this::<4>, "{6}{B}: Adapt 4.")
        .cost_change(less_per_other_artifact)],
    ..oracle::ETHERIUM_PTERAMANDER
};
