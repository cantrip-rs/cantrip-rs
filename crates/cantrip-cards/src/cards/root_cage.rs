use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Mercenaries don't untap during their controllers' untap steps" (CR 502.3): every Mercenary permanent (CR 109.2), whoever
/// controls it, stays tapped as the untap step begins - the creature type the Cage's text names, read through its words (CR
/// 205.3m, 612.2). A rule of the Cage, not an ability of the Mercenaries (CR 113.1a).
fn mercenaries_dont_untap(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Mercenary))
}

pub static CARD: CardDef = CardDef {
    untap_bans: &[mercenaries_dont_untap],
    ..oracle::ROOT_CAGE
};
