use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may pay {R}. If you do, return this card from your graveyard to your hand."
fn pay_to_return_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_return_this_to_hand(g, item, cost("{R}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>),
    abilities: &[triggered(triggers::DRAGON_YOU_CONTROL_ENTERS, pay_to_return_to_hand, "Whenever a Dragon you control enters, you may pay {R}. If you do, return this card from your graveyard to your hand.")
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SPIT_FLAME
};
