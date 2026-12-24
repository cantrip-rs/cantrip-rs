use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_MAKES_YOU_DISCARD_THIS,
            tokens::create_gnomes::<4>,
            "When a spell or ability an opponent controls causes you to discard this card, create four 1/1 colorless Gnome artifact creature tokens.",
        )
        .functions_in(WHERE_A_DISCARD_ENDS),
        ability(
            cost("{4}, {T}"),
            tokens::create_gnomes::<1>,
            "{4}, {T}: Create a 1/1 colorless Gnome artifact creature token.",
        ),
    ],
    ..oracle::METROGNOME
};

pub static EXTRA: &[&CardDef] = &[&tokens::GNOME];
