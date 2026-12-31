use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose two" (CR 700.2): the modes are carried out in the order printed (CR 608.2c), and the same mode cannot be chosen twice.
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_battlefield, "Return target creature card with mana value 2 or less from your graveyard to the battlefield.")
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD]),
    mode(effects::gain_life_amount::<4>, "You gain 4 life."),
    mode(effects::counter_first_target, "Counter target creature spell.").targets(&[targets::CREATURE_SPELL]),
    mode(effects::draw_a_card, "Draw a card."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::OJUTAIS_COMMAND };
