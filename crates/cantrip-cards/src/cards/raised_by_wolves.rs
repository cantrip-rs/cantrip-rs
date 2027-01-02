use cantrip_api::*;
use cantrip_mechanics::{attach, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature. When this Aura enters, create two 2/2 green Wolf creature tokens. Enchanted creature gets +1/+1 for each Wolf
/// you control." (CR 303.4, 603.6a, 613.4c): "you" is the Aura's controller, wherever the creature is, and the Wolves counted are
/// every Wolf permanent that player controls, the type read through the words of the Aura (CR 612).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, tokens::create_two_wolves, "When this Aura enters, create two 2/2 green Wolf creature tokens.")],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Wolf) }, false, 1, 1>,
        "Enchanted creature gets +1/+1 for each Wolf you control.",
    )],
    ..oracle::RAISED_BY_WOLVES
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
