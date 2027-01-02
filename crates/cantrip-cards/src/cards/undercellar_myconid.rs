use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_DIES,
            tokens::create_a_saproling,
            "Whenever this creature enters or dies, create a 1/1 green Saproling creature token.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::UNDERCELLAR_MYCONID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
