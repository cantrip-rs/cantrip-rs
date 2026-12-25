use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "When this enchantment leaves the battlefield, target opponent creates a 3/3 green Dinosaur creature token with
/// trample." (CR 603.10a: a leaves-the-battlefield ability; CR 111.1 for the token). The opponent, not the controller of
/// this enchantment, is the one who gets the token.
fn opponent_creates_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &tokens::GREEN_DINOSAUR_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The ETB is a permanent exile (CR 701.13a): nothing returns when this enchantment leaves.
        triggered(
            THIS_ENTERS,
            effects::exile_first_target,
            "When this enchantment enters, exile target creature an opponent controls with mana value 3 or less.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS_WITH_MANA_VALUE_3_OR_LESS]),
        triggered(
            THIS_LEAVES,
            opponent_creates_dinosaur,
            "When this enchantment leaves the battlefield, target opponent creates a 3/3 green Dinosaur creature token with trample.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::BAFFLING_END
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];
