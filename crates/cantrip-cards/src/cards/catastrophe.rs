use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "Destroy all lands or all creatures. Creatures destroyed this way can't be regenerated" (CR 608.2d, 701.8a, 701.19c): the
/// choice is made as the spell resolves, not as it is cast (its ruling), so it is no mode. A land that is also a creature can't be
/// regenerated when the lands are destroyed either, while any other land can. All of them are destroyed at once, so those creatures
/// are barred from regeneration first; one that can't be destroyed isn't destroyed this way, and isn't barred.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.ability.card;
    if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 1 {
        return effects::destroy_all_creatures_no_regen(g, item);
    }
    let barred: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && g.can_destroy(id)).collect();
    instruction(g, |g| {
        for creature in barred {
            g.add_effect(item.object, creature, EffectKind::CantBeRegenerated, Duration::EndOfTurn);
        }
    });
    effects::destroy_all_of_type::<{ CardType::Land as u8 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["Destroy all lands", "Destroy all creatures"],
    ..oracle::CATASTROPHE
};
