use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each other attacking creature gains fear until end of turn" (CR 702.36a, 611.2a): every attacker but this one, as one
/// instruction (CR 611.2c). The attackers are read as the trigger resolves (CR 608.2h).
fn each_other_attacker_gains_fear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).filter(|&id| id != item.object).collect();
    instruction(g, |g| {
        for id in others {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Fear);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_other_attacker_gains_fear,
        "Whenever this creature attacks, each other attacking creature gains fear until end of turn.",
    )],
    ..oracle::SMOGSTEED_RIDER
};
