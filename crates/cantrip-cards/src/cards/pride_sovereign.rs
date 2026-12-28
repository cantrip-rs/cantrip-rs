use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each other Cat you control." (CR 613.4c) and "{W}, {T}, Exert this creature: Create two
/// 1/1 white Cat creature tokens with lifelink." Exerting is part of the cost (CR 701.43a, 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}, {T}").and(EXERT),
        tokens::create_lifelink_cats::<2>,
        "{W}, {T}, Exert this creature: Create two 1/1 white Cat creature tokens with lifelink. (An exerted creature won't untap during your next untap step.)",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_other_subtype_you_control::<{ lands::sub(Subtype::Cat) }, 1, 1>,
        "This creature gets +1/+1 for each other Cat you control.",
    )],
    ..oracle::PRIDE_SOVEREIGN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_LIFELINK];
