use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{ward, NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            NONCREATURE_SPELL_YOU_CAST,
            effects::this_connives,
            "Whenever you cast a noncreature spell, Pharaoh Rama-Tut connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
        ),
    ],
    ..oracle::PHARAOH_RAMA_TUT
};
