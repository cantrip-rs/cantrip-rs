use cantrip_api::*;
use cantrip_mechanics::{damage_target, library, lands_you_control, targets};
use cantrip_oracle as oracle;

/// "Struggle deals damage to target creature equal to the number of lands you control." (CR 120.3): counted as it resolves.
fn struggle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as u32;
    damage_target(g, item, 0, lands);
    Ok(())
}

pub static STRUGGLE: CardDef = CardDef { spell: spell(&[targets::CREATURE], struggle), ..oracle::STRUGGLE };

/// "Each player shuffles their graveyard into their library." (CR 701.24), in turn order from the active player.
fn survive(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        library::shuffle_graveyard_into_library(g, player);
    }
    Ok(())
}

pub static SURVIVE: CardDef = CardDef { spell: spell(&[], survive), ..oracle::SURVIVE };

pub static CARD: CardDef = CardDef { split: Some((&STRUGGLE, &SURVIVE)), ..oracle::STRUGGLE_SURVIVE };
pub static EXTRA: &[&CardDef] = &[&STRUGGLE, &SURVIVE];
