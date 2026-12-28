use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// Flying and vigilance are core keywords. "Whenever a Dragon you control attacks, tap target nonland permanent an opponent
/// controls. That permanent doesn't untap during its controller's next untap step." (CR 508.3a, 701.26a, 502.3): once for each
/// attacking Dragon, this one too, "Dragon" read through the words of its text (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        effects::tap_and_keep_tapped,
        "Whenever a Dragon you control attacks, tap target nonland permanent an opponent controls. That permanent doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::OJUTAI_SOUL_OF_WINTER
};
