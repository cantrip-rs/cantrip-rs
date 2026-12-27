use cantrip_api::*;
use cantrip_mechanics::{morph, targets};
use cantrip_oracle as oracle;

/// "Target creature attacks target opponent this turn if able" (CR 508.1d): a requirement on that creature, whoever controls it, to
/// attack that player and no other, until the end of this turn. Nothing when either target is no longer legal, since the
/// instruction needs both (CR 608.2b). Morph {U} (CR 702.37a).
fn target_creature_attacks_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(opponent)) = (targets::object(g, item, 0), targets::player(g, item, 1)) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::MustAttackAt(Target::Player(opponent)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[ability(
        cost("{U}").and(TAP),
        target_creature_attacks_target_opponent,
        "{U}, {T}: Target creature attacks target opponent this turn if able.",
    )
    .targets(&[targets::CREATURE, targets::OPPONENT])],
    ..oracle::DULCET_SIRENS
};
