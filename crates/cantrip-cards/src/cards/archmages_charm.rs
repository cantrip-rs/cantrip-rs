use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    // "Counter target spell." (CR 701.6a).
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    // "Target player draws two cards." (CR 121.1).
    mode(effects::first_target_player_draws::<2>, "Target player draws two cards.").targets(&[targets::PLAYER]),
    // "Gain control of target nonland permanent with mana value 1 or less." (CR 115.1, 202.3, 611.2a): the control has no duration.
    mode(effects::gain_control_of_target, "Gain control of target nonland permanent with mana value 1 or less.")
        .targets(&[target(targets::nonland_permanent_with_mana_value_at_most::<1>)]),
]);

/// "Choose one —" (CR 700.2): the spell's controller chooses one of the three modes as it is cast; only the chosen mode happens.
pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ARCHMAGES_CHARM };
