use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Tap target creature an opponent controls. It loses all abilities until end of turn" (CR 701.26a, 611.2a): the chosen creature
/// is tapped, then loses all abilities until the end of the turn. A target that is no longer legal does nothing.
fn tap_and_lose_all_abilities_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else {
        return Ok(());
    };
    g.tap(creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tap_and_lose_all_abilities_until_end_of_turn,
        "When this creature enters, tap target creature an opponent controls. It loses all abilities until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::MERFOLK_TRICKSTER
};
