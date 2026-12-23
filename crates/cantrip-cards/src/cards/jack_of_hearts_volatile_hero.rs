use cantrip_api::*;
use cantrip_mechanics::{effects, power_up, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When Jack of Hearts dies, he deals damage equal to his power to each creature" (CR 603.10a, 120.3): the amount is his power as
/// he last existed on the battlefield (CR 113.7a, 608.2h), so counters or a pump he had before dying count.
fn dies_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    effects::damage_each_creature(g, item, power);
    Ok(())
}

/// "Discard your hand, then draw three cards. Put two +1/+1 counters on Jack of Hearts": the hand is discarded and three cards
/// drawn as it resolves, then the counters go on him.
fn power_up_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 3)?;
    effects::two_plus_one_counters_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_DIES, dies_damage, "When Jack of Hearts dies, he deals damage equal to his power to each creature."),
        power_up::ability(
            cost("{4}{R}{R}"),
            power_up_effect,
            "Power-up \u{2014} {4}{R}{R}: Discard your hand, then draw three cards. Put two +1/+1 counters on Jack of Hearts. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)",
        ),
    ],
    ..oracle::JACK_OF_HEARTS_VOLATILE_HERO
};
