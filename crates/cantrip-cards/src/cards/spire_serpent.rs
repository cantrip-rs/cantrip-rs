use cantrip_api::*;
use cantrip_mechanics::metalcraft;
use cantrip_mechanics::statics::{itself_with_metalcraft, plus_pt};
use cantrip_oracle as oracle;

/// "... and can attack as though it didn't have defender" (CR 702.3b, 609.4), while its controller controls three or more
/// artifacts (CR 207.2c). The creature keeps defender for everything else; only its attacks are permitted.
fn attacks_as_though_no_defender_with_metalcraft(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && metalcraft(q, asker)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself_with_metalcraft, plus_pt::<2, 2>, "Metalcraft \u{2014} As long as you control three or more artifacts, this creature gets +2/+2 and can attack as though it didn't have defender.")],
    attacks_despite_defender: &[attacks_as_though_no_defender_with_metalcraft],
    ..oracle::SPIRE_SERPENT
};
