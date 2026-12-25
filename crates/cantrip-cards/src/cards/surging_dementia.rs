use cantrip_api::*;
use cantrip_mechanics::{effects, ripple, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<1>),
    abilities: &[ripple::trigger::<4>(
        "Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)",
    )],
    ..oracle::SURGING_DEMENTIA
};
