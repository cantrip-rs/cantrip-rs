use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_sacrifice_a_permanent_with_mana_value_1_or_greater(
            "Ward\u{2014}Sacrifice a permanent with mana value 1 or greater. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays the cost.)",
        ),
        ability(TAP, |g, item| tokens::create(g, item.controller, &tokens::ELDRAZI_10_10, 1).map(drop), "{T}: Create a 10/10 colorless Eldrazi creature token."),
    ],
    ..oracle::ULAMOGS_DREADSIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_10_10];
