use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gains trample and '{G}: Regenerate this creature.'" (CR 611.2a, 613.1f): trample on the
/// target creature (CR 702.19a), then its granted regeneration as the card's delayed ability 0. Nothing if the target is gone (CR 608.2b).
fn target_gains_trample_and_regeneration(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        if let Some(creature) = targets::object(g, item, 0) {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        }
        delayed::first_target_gains_its_delayed_ability_until_end_of_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_gains_trample_and_regeneration),
    // The granted ability (the card's delayed ability 0).
    delayed: &[ability(cost("{G}"), regenerate::this_effect, "{G}: Regenerate this creature.")],
    ..oracle::RUN_WILD
};
