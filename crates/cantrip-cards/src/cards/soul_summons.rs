use cantrip_api::*;
use cantrip_mechanics::manifest;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], manifest::controller_manifests), ..oracle::SOUL_SUMMONS };
