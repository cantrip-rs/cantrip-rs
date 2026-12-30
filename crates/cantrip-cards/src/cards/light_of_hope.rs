use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — You gain 4 life; Destroy target enchantment; or Put a +1/+1 counter on target creature." (CR 700.2, 119.3,
/// 701.8a, 122.1a). The chosen mode's target is picked on the cast; the mode with no target always works.
static MODAL: ModalDef = modes(&[
    mode(|g, item| effects::gain_life(g, item, 4), "You gain 4 life."),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::LIGHT_OF_HOPE };
