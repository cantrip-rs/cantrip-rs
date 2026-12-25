use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Target creature gains your choice of first strike or vigilance until end of turn. If that creature is equipped, it gains first
/// strike and vigilance until end of turn instead." (CR 608.2d, 611.2a, 702.7, 702.20). Whether it is equipped is read as this
/// resolves (CR 608.2h): an unequipped creature gets the choice, an equipped one gets both keywords, with no choice asked. Both
/// keywords go in one instruction (`Game::one_instruction`), since they change the target twice in one sentence.
fn first_strike_or_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if attach::equipment_attached_to(g, creature).is_empty() {
        effects::gain_your_choice_until_end_of_turn(g, item, &CARD, creature, &[Keyword::FirstStrike, Keyword::Vigilance])
    } else {
        g.one_instruction(&mut |g| {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
            Ok(())
        })
    }
}

/// "Equip abilities you activate cost {1} less to activate." (CR 601.2f, 702.6): every equip ability this player activates, of
/// any Equipment or creature, is one mana cheaper; the cost reduction applies whatever the Equipment is attached to.
fn equip_abilities_you_activate_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.activated_ability(ability).is_some_and(|d| d.equip) { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        first_strike_or_vigilance,
        "At the beginning of combat on your turn, target creature gains your choice of first strike or vigilance until end of turn. If that creature is equipped, it gains first strike and vigilance until end of turn instead.",
    )
    .targets(&[targets::CREATURE])],
    // "Equip abilities you activate cost {1} less to activate."
    cost_changes: &[equip_abilities_you_activate_cost_one_less],
    labels: &["First strike", "Vigilance"],
    ..oracle::OWYN_LADY_OF_ROHAN
};
