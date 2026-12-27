use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_trample};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

const GRANTED: &str = "Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.";

/// "Put that many +1/+1 counters on it" (CR 510.2, 122.1): the damage dealt to the player, the trigger's amount, on the
/// creature that has the ability; one that has left gets none (CR 400.7).
fn that_many_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, item.matched_damage_amount() as i32);
    Ok(())
}

/// "Equipped creature has trample and [the ability]" (CR 613.1f): one effect in layer 6.
fn have_trample_and_the_counter_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_trample(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, that_many_counters, GRANTED).damage_amount()],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_trample_and_the_counter_ability,
        "Equipped creature has trample and \"Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.\"",
    )],
    ..oracle::POWER_FIST
};
