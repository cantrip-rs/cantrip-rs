use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, Sacrifice two artifacts: Destroy target artifact." (CR 602.2, 701.8, 701.21a): the mana and two artifacts (any two
/// the controller controls) are paid as the ability is activated; the target is any artifact.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(sacrifice(2, targets::filters::artifact)), effects::destroy_first_target, "{R}, Sacrifice two artifacts: Destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::KRARK_CLAN_ENGINEERS
};
