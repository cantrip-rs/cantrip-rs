use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { mana_only_from: SourceKinds::of(SourceKind::Creature), ..oracle::MYR_SUPERION };
