use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature an opponent controls attacks you this turn if able" (CR 508.1d): the targeted creature must attack the
/// Siren's controller in the turn's combat (`EffectKind::MustAttackAt`, the requirement of the Kytheon and Ursine Monstrosity
/// precedents), until the end of this turn. Nothing if the target is gone (CR 608.2b).
fn attack_you_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::MustAttackAt(Target::Player(item.controller)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, attack_you_this_turn, "{T}: Target creature an opponent controls attacks you this turn if able.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::ALLURING_SIREN
};
