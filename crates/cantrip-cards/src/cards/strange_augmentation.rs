use cantrip_api::*;
use cantrip_mechanics::{attach, statics, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Delirium - Enchanted creature gets an additional +2/+2 as long as there are four or more card types among cards in your
/// graveyard" (CR 207.2c, 604.1): the enchanted creature, while the Aura's controller has delirium (`statics::delirium`, judged on the
/// Aura's controller's graveyard as the layers make it).
fn enchanted_creature_while_delirium(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(view, source, affected, so_far) && statics::delirium(view, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            plus_pt::<1, 1>,
            "Enchanted creature gets +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            enchanted_creature_while_delirium,
            plus_pt::<2, 2>,
            "Delirium \u{2014} Enchanted creature gets an additional +2/+2 as long as there are four or more card types among cards in your graveyard.",
        ),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::STRANGE_AUGMENTATION
};
