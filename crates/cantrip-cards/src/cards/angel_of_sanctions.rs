use cantrip_api::*;
use cantrip_mechanics::{embalm, may_exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            may_exile_target_until_leaves_effect,
            "When this creature enters, you may exile target nonland permanent an opponent controls until this creature leaves the battlefield.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
        embalm::ability(
            mana("{5}{W}"),
            "Embalm {5}{W} ({5}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Angel with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::ANGEL_OF_SANCTIONS
};
