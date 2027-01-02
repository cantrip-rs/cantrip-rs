use cantrip_api::*;
use cantrip_mechanics::{effects, power_up, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "He deals that much damage to any other target" (CR 120.3, 608.2h): all the damage dealt to him at once, with him as its source,
/// as he last was if he has left.
fn he_deals_that_much_damage_to_any_other_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.target(0), item.matched_damage_amount());
    Ok(())
}

/// "Put two +1/+1 counters on Black Panther. Other creatures you control get +2/+2 until end of turn." (CR 122.1, 611.2c): the
/// counters go on only while he is still the permanent (CR 400.7); the other creatures are those there as the ability resolves.
fn two_counters_and_the_others_get_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 2>(g, item)?;
    g.end_sentence();
    effects::other_creatures_you_control_get::<2, 2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_TAKES_DAMAGE,
            he_deals_that_much_damage_to_any_other_target,
            "Whenever Black Panther is dealt damage, he deals that much damage to any other target.",
        )
        .damage_amount()
        .targets(&[targets::ANY_OTHER_TARGET]),
        power_up::ability(
            cost("{5}{W}{W}"),
            two_counters_and_the_others_get_two,
            "Power-up \u{2014} {5}{W}{W}: Put two +1/+1 counters on Black Panther. Other creatures you control get +2/+2 until end of turn.",
        ),
    ],
    ..oracle::BLACK_PANTHER_MOST_DANGEROUS
};
