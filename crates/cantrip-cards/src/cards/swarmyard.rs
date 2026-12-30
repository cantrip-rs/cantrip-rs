use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Target Insect, Rat, Spider, or Squirrel": any permanent with one of those types, a creature or not (CR 109.2).
fn insect_rat_spider_or_squirrel(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Insect, Subtype::Rat, Subtype::Spider, Subtype::Squirrel])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, regenerate::target_effect, "{T}: Regenerate target Insect, Rat, Spider, or Squirrel.")
            .targets(&[target(insect_rat_spider_or_squirrel)]),
    ],
    ..oracle::SWARMYARD
};
