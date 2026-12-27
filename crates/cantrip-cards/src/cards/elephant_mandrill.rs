use cantrip_api::*;
use cantrip_mechanics::{artifacts_your_opponents_control, pump, tokens, triggers::{BEGINNING_OF_YOUR_COMBAT, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, this creature gets +1/+1 until end of turn for each artifact your opponents control"
/// (CR 611.2a): a continuous effect from this creature, its power and toughness counted as the trigger resolves.
fn pump_for_opponents_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = artifacts_your_opponents_control(g, item.controller) as i32;
    pump(g, item.object, item.object, n, n);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::each_player_creates_a_food, "When this creature enters, each player creates a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            pump_for_opponents_artifacts,
            "At the beginning of combat on your turn, this creature gets +1/+1 until end of turn for each artifact your opponents control.",
        ),
    ],
    ..oracle::ELEPHANT_MANDRILL
};
