use cantrip_api::*;
use cantrip_mechanics::{effects, meld, triggers};
use cantrip_oracle as oracle;

const SCAVENGERS: &str = "Midnight Scavengers";

/// "If you both own and control this creature and a creature named Midnight Scavengers" (CR 603.4): asked as the ability
/// triggers and again as it resolves.
fn own_and_control_both(q: &dyn Query, asker: &Asker) -> bool {
    meld::own_and_control_both(q, asker, SCAVENGERS)
}

/// "Exile them, then meld them into Chittering Host." (CR 701.42a, 713.1a, 608.2c)
fn exile_then_meld(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    meld::exile_then_meld(g, item, SCAVENGERS)
}

/// "Other creatures you control get +1/+0 and gain menace until end of turn." (CR 611.2c): the creatures there as it resolves.
fn others_get_power_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 1, 0, &[Keyword::Menace]);
    Ok(())
}

/// The meld card of Graf Rats and Midnight Scavengers (CR 713.1a): a combined back face, which has no characteristics outside
/// the melded permanent (CR 713.1b). Haste and menace are core keywords.
pub static CHITTERING_HOST: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        others_get_power_and_menace,
        "When this creature enters, other creatures you control get +1/+0 and gain menace until end of turn.",
    )],
    ..oracle::CHITTERING_HOST
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::BEGINNING_OF_YOUR_COMBAT, exile_then_meld, "At the beginning of combat on your turn, if you both own and control this creature and a creature named Midnight Scavengers, exile them, then meld them into Chittering Host.")
        .condition(own_and_control_both)],
    meld: Some(Meld { with: SCAVENGERS, into: &CHITTERING_HOST }),
    ..oracle::GRAF_RATS
};
