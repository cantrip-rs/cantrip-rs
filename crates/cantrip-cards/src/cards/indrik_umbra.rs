use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_first_strike, "Enchanted creature gets +4/+4 and has first strike, and all creatures able to block it do so."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<4, 4>, "Enchanted creature gets +4/+4 and has first strike, and all creatures able to block it do so.").continues(),
    ],
    // "All creatures able to block it do so" (CR 509.1c): the Aura's own rule, no ability of the creature.
    block_requirements: &[attach::creatures_able_to_block_enchanted_creature_do_so],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::INDRIK_UMBRA
};
