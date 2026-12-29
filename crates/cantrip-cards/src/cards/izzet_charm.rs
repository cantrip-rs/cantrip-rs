use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — Counter target noncreature spell unless its controller pays {2}; Izzet Charm deals 2 damage to target
/// creature; or draw two cards, then discard two cards." (CR 700.2, 701.6a, 118.12a, 120.3, 121.1).
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target_unless_pays::<2>, "Counter target noncreature spell unless its controller pays {2}.")
        .targets(&[targets::NONCREATURE_SPELL]),
    mode(effects::damage_first_target::<2>, "Izzet Charm deals 2 damage to target creature.").targets(&[targets::CREATURE]),
    mode(effects::draw_then_discard::<2, 2>, "Draw two cards, then discard two cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::IZZET_CHARM };
