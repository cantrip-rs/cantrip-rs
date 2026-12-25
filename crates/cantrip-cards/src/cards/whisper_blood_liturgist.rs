use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(2, targets::filters::creature)),
        effects::return_first_target_to_battlefield,
        "{T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::WHISPER_BLOOD_LITURGIST
};
