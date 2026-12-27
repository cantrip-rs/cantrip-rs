use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "Destroy all lands or all creatures. Creatures destroyed this way can't be regenerated" (CR 608.2d, 701.8a, 701.19c): the
/// choice is made as the spell resolves, not as it is cast (its ruling), so it is no mode. A land that is also a creature can't be
/// regenerated when the lands are destroyed either, while any other land can, all of them destroyed at once. One that isn't destroyed
/// this way (indestructible, a shield counter) can be regenerated later.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.ability.card;
    if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 1 {
        return effects::destroy_all_creatures_no_regen(g, item);
    }
    let lands: Vec<Together> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Land))
        .map(|permanent| match g.chars(permanent).is(CardType::Creature) {
            true => Together::DestroyNoRegen { permanent },
            false => Together::Destroy { permanent, by_rules: false },
        })
        .collect();
    g.together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["Destroy all lands", "Destroy all creatures"],
    ..oracle::CATASTROPHE
};
