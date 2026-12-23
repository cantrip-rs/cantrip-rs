use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::haunt::{self, THE_CREATURE_THIS_CARD_HAUNTS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<1>),
    abilities: &[
        haunt::spell_trigger("Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)"),
        triggered(THE_CREATURE_THIS_CARD_HAUNTS_DIES, effects::target_player_discards::<1>, "When the creature this card haunts dies, target player discards a card.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::CRY_OF_CONTRITION
};
