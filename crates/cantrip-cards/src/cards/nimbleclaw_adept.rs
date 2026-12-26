use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::untap_targets,
        "Bigby's Hand \u{2014} {T}: Untap two other target permanents. Activate only as a sorcery and only once each turn.",
    )
    .targets(&[targets::OTHER_PERMANENT.between(2, 2)])
    .sorcery_speed()
    .once_each_turn()],
    ..oracle::NIMBLECLAW_ADEPT
};
