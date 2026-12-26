use cantrip_api::*;
use cantrip_mechanics::{choose, effects, kicker as kicked, select};
use cantrip_oracle as oracle;

/// "Choose up to X creatures and/or planeswalkers you control, where X is the number of times this spell was kicked. Those
/// permanents phase out. Temporal Firestorm deals 5 damage to each creature and each planeswalker." (CR 702.33c, 608.2c): one for
/// each of its two kickers paid, chosen as it resolves; those that phased out are dealt nothing (CR 702.26d).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let times = u32::from(kicked::with_first(item)) + u32::from(kicked::with_second(item));
    if times > 0 {
        let yours = g
            .permanents_of(you)
            .into_iter()
            .filter(|&id| {
                let chars = g.chars(id);
                chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
            })
            .collect();
        let chosen = choose::select(g, you, item.object, Purpose::Choose, yours, select::cards(select::up_to(times)))?;
        g.phase_out(&chosen);
        g.end_sentence();
    }
    effects::damage_each_creature_and_planeswalker(g, item, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{W}")),
    optional_cost: Some(kicked::and_or(cost("{1}{U}"))),
    labels: &["Cast without its {1}{U} kicker", "Kicker {1}{U}: one more permanent may phase out"],
    spell: spell(&[], effect),
    ..oracle::TEMPORAL_FIRESTORM
};
