use cantrip_api::*;
use cantrip_mechanics::replacements::plus_one_counters_applies;
use cantrip_mechanics::{mana, replacements, targets};
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1 counters are put on
/// that permanent instead." (CR 122.6, 614.1a.) A permanent is any of the permanent card types (CR 110.4a).
fn applies(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    plus_one_counters_applies(
        q,
        asker,
        proposal,
        CounterKind::PlusOne,
        &targets::PERMANENT_CARD_TYPES,
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        mana::current_power_of_one_color(),
        "{T}: Add X mana of any one color, where X is this creature's power.",
    )],
    replacements: &[replacement(ReplacementKind::Counters, applies, replacements::plus_one_counters_apply_to_proposal, "puts one more +1/+1 counter")],
    ..oracle::KAMI_OF_WHISPERED_HOPES
};
