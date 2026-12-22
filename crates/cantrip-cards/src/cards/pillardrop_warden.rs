use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP).and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand. Activate only as a sorcery.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])
    .sorcery_speed()],
    ..oracle::PILLARDROP_WARDEN
};
