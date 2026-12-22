use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Reach (This creature can block creatures with flying.)",
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_you_control,
            statics::plus_pt::<1, 0>,
            "Other creatures you control get +1/+0.",
        ),
    ],
    abilities: &[
        triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
        |g, item| effects::draw(g, item, 1),
        "Whenever you attack with two or more creatures, draw a card.",
    ),
    ],
    ..oracle::ESCARPMENT_FORTRESS
};
