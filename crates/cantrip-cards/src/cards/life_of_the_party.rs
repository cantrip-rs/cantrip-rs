use cantrip_api::*;
use cantrip_mechanics::copy::not_a_token;
use cantrip_mechanics::goad::goad_for;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_ENTERS};
use cantrip_mechanics::{creatures_you_control, pump};
use cantrip_oracle as oracle;

/// "If it's not a token, each opponent creates a token that's a copy of it. The tokens are goaded for the rest of the game."
/// The tokens enter together, each a copy of the creature as it is or last existed (CR 707.2, 608.2h), and the ability's controller goads
/// them all. They are tokens, so their own entries copy nothing (`not_a_token`).
fn each_opponent_copies_it_goaded(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let copies: Vec<(Copiable, PlayerId)> = opponents.into_iter().map(|opponent| (g.copiable_values(item.object), opponent)).collect();
    let tokens = g.create_token_copies_together(&copies)?;
    instruction(g, |g| {
        for token in tokens {
            goad_for(g, item, token, Duration::Indefinite);
        }
    });
    Ok(())
}

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creatures you control."
fn attacks_pumped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creatures_you_control(g, item.controller) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, each_opponent_copies_it_goaded, "When this creature enters, if it's not a token, each opponent creates a token that's a copy of it. The tokens are goaded for the rest of the game. (They attack each combat if able and attack a player other than you if able.)")
            .condition(not_a_token),
        triggered(THIS_ATTACKS, attacks_pumped, "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creatures you control."),
    ],
    ..oracle::LIFE_OF_THE_PARTY
};
