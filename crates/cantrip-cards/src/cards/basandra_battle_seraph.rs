use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Players can't cast spells during combat" (CR 506.1, 101.2): a cast rule that allows nothing in the combat steps, from
/// the beginning of combat to the end of combat.
fn no_spells_during_combat(q: &dyn Query, _: &Asker, _: PlayerId, _: Zone) -> bool {
    !combat::during_combat(q)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        combat::target_creature_attacks_this_turn_if_able,
        "{R}: Target creature attacks this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    cast_rules: &[no_spells_during_combat],
    ..oracle::BASANDRA_BATTLE_SERAPH
};
