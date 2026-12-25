use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "The number of tapped artifacts and/or creatures you control" (CR 109.4, 608.2h): every permanent `player` controls that is
/// tapped and is an artifact or a creature, read through the layers as the ability resolves. A creature that taps to attack
/// counts itself (CR 508.1f), so Aang and Katara's attack trigger counts Aang and Katara.
fn tapped_artifacts_and_creatures_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| q.obj(id).tapped && (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature)))
        .count()
}

/// "Create X 1/1 white Ally creature tokens, where X is the number of tapped artifacts and/or creatures you control" (CR 111.1,
/// 608.2h): X is counted as the ability resolves, under the controller of the trigger. With none tapped, no token is made.
fn create_allies_for_tapped_artifacts_and_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = tapped_artifacts_and_creatures_you_control(g, item.controller);
    tokens::create(g, item.controller, &tokens::ALLY, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        create_allies_for_tapped_artifacts_and_creatures,
        "Whenever Aang and Katara enter or attack, create X 1/1 white Ally creature tokens, where X is the number of tapped artifacts and/or creatures you control.",
    )],
    ..oracle::AANG_AND_KATARA
};

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
