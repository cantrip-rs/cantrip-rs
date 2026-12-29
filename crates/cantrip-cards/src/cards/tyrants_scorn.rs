use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): "destroy target creature with mana value 3 or less" is judged as the spell resolves (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target creature with mana value 3 or less.")
        .targets(&[target(targets::creature_with_mana_value_at_most::<3>)]),
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::TYRANTS_SCORN };
