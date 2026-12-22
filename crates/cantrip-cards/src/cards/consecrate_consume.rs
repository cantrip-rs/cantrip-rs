use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets};
use cantrip_oracle as oracle;

/// Consecrate: "Exile target card from a graveyard. Draw a card."
fn exile_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    effects::draw(g, item, 1)
}

/// Consume: "Target player sacrifices a creature with the greatest power among creatures they control. You gain life equal to
/// its power." The power is the sacrificed creature's as it last existed on the battlefield (CR 608.2h, the ruling); with nothing
/// sacrificed there is none, and a power below 0 gains no life (CR 107.1b).
fn sacrifice_then_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let left = greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &[player])?;
    let power = left.permanents().first().map_or(0, |&creature| targets::power_or_last_known(g, creature));
    effects::gain_life(g, item, power.max(0))
}

pub static CONSECRATE: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], exile_then_draw),
    ..oracle::CONSECRATE
};

pub static CONSUME: CardDef = CardDef { spell: spell(&[targets::PLAYER], sacrifice_then_gain_life), ..oracle::CONSUME };

pub static CARD: CardDef = CardDef { split: Some((&CONSECRATE, &CONSUME)), ..oracle::CONSECRATE_CONSUME };

pub static EXTRA: &[&CardDef] = &[&CONSECRATE, &CONSUME];
