use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Creatures with power 1 or less don't untap during their controllers' untap steps" (CR 502.3): every player's, judged as each
/// untap step begins; a power below 0 is 1 or less too.
fn creature_with_power_1_or_less(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    filters::creature(q, asker, id) && q.chars(id).power.is_some_and(|power| power <= 1)
}

pub static CARD: CardDef = CardDef {
    untap_bans: &[creature_with_power_1_or_less],
    ..oracle::JUNTU_STAKES
};
