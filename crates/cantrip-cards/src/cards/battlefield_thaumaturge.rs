use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, this creature gains hexproof until end of turn." (CR 603.2,
/// 702.11a, 611.2a): the trigger's source gains hexproof for the rest of the turn, so opponents' spells and abilities cannot target it; its
/// controller's still can.
fn this_gains_hexproof_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Hexproof)
}

/// "Each instant and sorcery spell you cast costs {1} less to cast for each creature it targets." (CR 601.2c, 601.2f, 118.7a): {1} for
/// each different creature among the targets announced for the spell, even if the spell targets one of them more than once (ruling
/// of 2014-04-26). "Creature" means a permanent (CR 109.2), so a creature card in a graveyard or a creature spell is not counted.
fn instants_and_sorceries_you_cast_cost_less_for_each_creature_targeted(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let is_creature = |t: &Target| matches!(*t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature));
    let creatures = targets.iter().enumerate().filter(|&(i, t)| is_creature(t) && !targets[..i].contains(t)).count();
    cost_reduction::instants_and_sorceries_you_cast_cost_less_by(q, source, player, costed, creatures as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        this_gains_hexproof_until_end_of_turn,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, this creature gains hexproof until end of turn.",
    )],
    cost_changes: &[instants_and_sorceries_you_cast_cost_less_for_each_creature_targeted],
    ..oracle::BATTLEFIELD_THAUMATURGE
};
