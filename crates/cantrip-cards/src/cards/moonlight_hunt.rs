use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Choose target creature you don't control. Each creature you control that's a Wolf or a Werewolf deals damage equal to its
/// power to that creature." (CR 608.2b, 608.2c, 120.3): every Wolf and Werewolf creature its controller has as it resolves, by
/// the layers and the words of this card (CR 612), each the source of its own damage, all dealt at once. One that
/// is both deals damage once. A target no longer legal keeps the spell from resolving.
fn wolves_bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(victim) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let (wolf, werewolf) = (words.subtype(Subtype::Wolf), words.subtype(Subtype::Werewolf));
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && (chars.has_subtype(wolf) || chars.has_subtype(werewolf))
        })
        .map(|id| (id, Target::Object(victim), fight::damage_equal_to_power(&*g, id)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], wolves_bite), ..oracle::MOONLIGHT_HUNT };
