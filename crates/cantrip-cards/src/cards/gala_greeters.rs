use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Choose one that hasn't been chosen this turn" (CR 700.2): a mode chosen earlier in the turn is not offered, and with all three
/// chosen the ability is removed from the stack (CR 603.3c).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(tokens::create_a_tapped_treasure, "Create a tapped Treasure token."),
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
])
.allowed(history::mode_not_chosen_this_turn);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        &MODAL,
        "Alliance \u{2014} Whenever another creature you control enters, choose one that hasn't been chosen this turn \u{2014} Put a +1/+1 counter on this creature; or create a tapped Treasure token; or you gain 2 life.",
    )],
    ..oracle::GALA_GREETERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
