use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. Untap it." (CR 603.2, 613.4c, 701.26b):
/// the pump and then the untap are one ability, so an untapped Weird still gets the pump and a tapped one is untapped after it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        |g, item| {
            effects::this_gets::<1, 1>(g, item)?;
            effects::untap_self(g, item)
        },
        "Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. Untap it.",
    )],
    ..oracle::BLISTERCOIL_WEIRD
};
