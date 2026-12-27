use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Gadrak can't attack unless you control four or more artifacts." (CR 508.1c): judged as attackers are declared, for Gadrak alone.
fn cant_attack_unless_you_control_four_artifacts(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    attacker != asker.source || artifacts_you_control(q, asker.controller) >= 4
}

/// "At the beginning of your end step, create a Treasure token for each nontoken creature that died this turn." (CR 111.10a, 700.4):
/// the creatures that went from the battlefield to a graveyard this turn, tokens left out by what they were (CR 111.1).
fn treasure_for_each_nontoken_creature_that_died(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let q: &dyn Game = g;
    let died = history::creatures_died_this_turn_that(q, None, |lk| !q.obj(lk.id).token);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, died as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[cant_attack_unless_you_control_four_artifacts],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        treasure_for_each_nontoken_creature_that_died,
        "At the beginning of your end step, create a Treasure token for each nontoken creature that died this turn.",
    )],
    ..oracle::GADRAK_THE_CROWN_SCOURGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
