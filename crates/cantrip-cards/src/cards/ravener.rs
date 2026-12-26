use cantrip_api::*;
use cantrip_mechanics::ravenous;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, target creature attacks target opponent this turn if able." The targeted creature must attack the
/// targeted opponent in this turn's combat (CR 508.1d), until the end of this turn (`EffectKind::MustAttackAt`, the requirement used by
/// Alluring Siren). Nothing if either target is gone (CR 608.2b).
fn must_attack_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(opponent) = targets::player(g, item, 1) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::MustAttackAt(Target::Player(opponent)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When this creature enters, if X is 5 or more, draw a card."),
        triggered(THIS_ENTERS, must_attack_opponent, "When this creature enters, target creature attacks target opponent this turn if able.")
            .targets(&[targets::CREATURE, targets::OPPONENT]),
    ],
    ..oracle::RAVENER
};
