use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on equipped creature. If equipped creature is a Vampire, put two +1/+1 counters on it instead" (CR 608.2h,
/// 205.3m): the creature this Equipment is attached to as the ability resolves, and nothing if it is not attached to a creature.
/// Two counters if that creature has the Vampire creature subtype (CR 205.3m) at resolution. Lost Jitte prints the one-counter form.
fn plus_one_counter_on_equipped_creature_two_if_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    if let Some(creature) = g.obj(item.object).attached_to {
        let counters = if g.chars(creature).has_subtype(vampire) { 2 } else { 1 };
        g.add_counters(creature, CounterKind::PlusOne, counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DIES,
            plus_one_counter_on_equipped_creature_two_if_vampire,
            "Whenever a creature dies, put a +1/+1 counter on equipped creature. If equipped creature is a Vampire, put two +1/+1 counters on it instead.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::BLADE_OF_THE_BLOODCHIEF
};
