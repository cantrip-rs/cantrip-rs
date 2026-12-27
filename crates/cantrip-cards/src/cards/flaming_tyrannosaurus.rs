use cantrip_api::*;
use cantrip_mechanics::effects::{damage_first_target, plus_one_counter_on_this, this_deals_its_power_to_each_opponent};
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "This creature deals 3 damage to any target. Then put a +1/+1 counter on this creature." (CR 120.3, 608.2c): the damage first,
/// so the counter is not yet on as it is dealt. A target illegal as it resolves leaves the ability unresolved, counter and all.
fn damage_then_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_first_target::<3>(g, item)?;
    g.end_sentence();
    plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
            damage_then_counter,
            "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, this creature deals 3 damage to any target. Then put a +1/+1 counter on this creature.",
        )
        .targets(&[targets::ANY]),
        triggered(triggers::THIS_DIES, this_deals_its_power_to_each_opponent, "When this creature dies, it deals damage equal to its power to each opponent."),
    ],
    ..oracle::FLAMING_TYRANNOSAURUS
};
