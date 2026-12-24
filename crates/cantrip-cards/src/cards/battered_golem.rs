use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(
        triggers::ARTIFACT_ENTERS,
        effects::may_untap_this_if_tapped,
        "Whenever an artifact enters, you may untap this creature.",
    )],
    ..oracle::BATTERED_GOLEM
};
