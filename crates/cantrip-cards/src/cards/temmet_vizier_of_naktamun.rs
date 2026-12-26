use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, embalm, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            effects::target_creature_gets_and_cant_be_blocked_this_turn::<1, 1>,
            "At the beginning of combat on your turn, target creature token you control gets +1/+1 until end of turn and can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE_TOKEN_YOU_CONTROL]),
        embalm::ability(
            mana("{3}{W}{U}"),
            "Embalm {3}{W}{U} ({3}{W}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::TEMMET_VIZIER_OF_NAKTAMUN
};
