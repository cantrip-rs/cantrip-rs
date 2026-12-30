use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens::{self, SAPROLING}};
use cantrip_oracle as oracle;

/// "Return target permanent card from your graveyard to your hand. If a creature died this turn, create two 1/1 green Saproling
/// creature tokens" (CR 608.2c, 700.4): the death check is made as the spell resolves, after the return, and any creature that died
/// this turn counts, a token's included, the opponent's too. The tokens are not made if the target has left the graveyard and the
/// spell does nothing (CR 608.2b).
fn return_then_two_saprolings_if_a_creature_died(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if history::creatures_died_this_turn(g, None) > 0 {
        tokens::create(g, item.controller, &SAPROLING, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], return_then_two_saprolings_if_a_creature_died),
    ..oracle::FUNGAL_REBIRTH
};

pub static EXTRA: &[&CardDef] = &[&SAPROLING];
